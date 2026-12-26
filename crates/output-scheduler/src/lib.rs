//! Monotonic, bounded, latest-frame output scheduling.
//!
//! The scheduler owns the driver on a dedicated thread. Pending updates are
//! coalesced by application universe ID; active universes are refreshed at each
//! tick, even when their data has not changed.

use std::{
    collections::BTreeMap,
    sync::{Arc, Condvar, Mutex, MutexGuard},
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

use open_dmx_domain::{DmxFrame, UniverseId};
use open_dmx_output_api::{DriverState, OutputDriver};

#[derive(Debug, Clone)]
pub struct SchedulerConfig {
    pub frame_interval: Duration,
    pub max_universes: usize,
}

impl Default for SchedulerConfig {
    fn default() -> Self {
        Self { frame_interval: Duration::from_millis(25), max_universes: 64 }
    }
}

impl SchedulerConfig {
    fn validate(&self) -> Result<(), SchedulerError> {
        if self.frame_interval < Duration::from_millis(23) {
            return Err(SchedulerError::InvalidConfiguration("frame_interval must be at least 23 ms".into()));
        }
        if self.max_universes == 0 {
            return Err(SchedulerError::InvalidConfiguration("max_universes must be greater than zero".into()));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UniverseOutputStats {
    pub frames_sent: u64,
    pub send_errors: u64,
    pub last_error: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SchedulerStats {
    pub frames_received: u64,
    pub frames_coalesced: u64,
    pub frames_rejected: u64,
    pub frames_sent: u64,
    pub send_errors: u64,
    pub ticks: u64,
    pub active_universes: usize,
    pub driver_state: DriverState,
    pub last_error: Option<String>,
    pub per_universe: BTreeMap<UniverseId, UniverseOutputStats>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SchedulerError {
    InvalidConfiguration(String),
    QueueFull { limit: usize },
    Stopped,
    DriverStart(String),
    WorkerPanicked,
}

struct MailboxState {
    pending: BTreeMap<UniverseId, DmxFrame>,
    active: BTreeMap<UniverseId, DmxFrame>,
    shutdown: bool,
    stats: SchedulerStats,
}

struct Shared {
    state: Mutex<MailboxState>,
    changed: Condvar,
    max_universes: usize,
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, MailboxState> {
        self.state.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

#[derive(Clone)]
pub struct SchedulerHandle { shared: Arc<Shared> }

impl SchedulerHandle {
    pub fn submit_frame(&self, universe: UniverseId, frame: DmxFrame) -> Result<(), SchedulerError> {
        let mut state = self.shared.lock();
        if state.shutdown { return Err(SchedulerError::Stopped); }

        let already_known = state.pending.contains_key(&universe) || state.active.contains_key(&universe);
        let known_universes = state.active.len()
            + state.pending.keys().filter(|id| !state.active.contains_key(id)).count();

        if !already_known && known_universes >= self.shared.max_universes {
            state.stats.frames_rejected = state.stats.frames_rejected.saturating_add(1);
            return Err(SchedulerError::QueueFull { limit: self.shared.max_universes });
        }

        state.stats.frames_received = state.stats.frames_received.saturating_add(1);
        if state.pending.insert(universe, frame).is_some() {
            state.stats.frames_coalesced = state.stats.frames_coalesced.saturating_add(1);
        }
        self.shared.changed.notify_one();
        Ok(())
    }

    /// Atomically enqueue a complete multi-universe update. Capacity is checked
    /// for the whole batch before any pending frame is changed.
    pub fn submit_frames(
        &self,
        frames: BTreeMap<UniverseId, DmxFrame>,
    ) -> Result<(), SchedulerError> {
        let mut state = self.shared.lock();
        if state.shutdown { return Err(SchedulerError::Stopped); }
        if frames.is_empty() { return Ok(()); }

        let new_universes = frames.keys()
            .filter(|id| !state.active.contains_key(id) && !state.pending.contains_key(id))
            .count();
        let known_universes = state.active.len()
            + state.pending.keys().filter(|id| !state.active.contains_key(id)).count();
        if known_universes + new_universes > self.shared.max_universes {
            state.stats.frames_rejected = state.stats.frames_rejected
                .saturating_add(frames.len() as u64);
            return Err(SchedulerError::QueueFull { limit: self.shared.max_universes });
        }

        for (universe, frame) in frames {
            state.stats.frames_received = state.stats.frames_received.saturating_add(1);
            if state.pending.insert(universe, frame).is_some() {
                state.stats.frames_coalesced = state.stats.frames_coalesced.saturating_add(1);
            }
        }
        self.shared.changed.notify_one();
        Ok(())
    }

    pub fn stats(&self) -> SchedulerStats { self.shared.lock().stats.clone() }

    /// Clone the scheduler's latest active DMX frames for monitoring/recording.
    pub fn snapshot_frames(&self) -> BTreeMap<UniverseId, DmxFrame> {
        self.shared.lock().active.clone()
    }
}

pub struct OutputScheduler {
    handle: SchedulerHandle,
    worker: Option<JoinHandle<()>>,
}

impl OutputScheduler {
    pub fn start<D>(mut driver: D, config: SchedulerConfig) -> Result<Self, SchedulerError>
    where D: OutputDriver + Send + 'static {
        config.validate()?;
        let shared = Arc::new(Shared {
            state: Mutex::new(MailboxState {
                pending: BTreeMap::new(),
                active: BTreeMap::new(),
                shutdown: false,
                stats: SchedulerStats { driver_state: DriverState::Stopped, ..SchedulerStats::default() },
            }),
            changed: Condvar::new(),
            max_universes: config.max_universes,
        });

        let worker_shared = Arc::clone(&shared);
        let (ready_tx, ready_rx) = std::sync::mpsc::sync_channel::<Result<(), String>>(1);
        let worker = thread::Builder::new().name("open-dmx-output".into()).spawn(move || {
            if let Err(error) = driver.start() {
                let _ = ready_tx.send(Err(format!("{error:?}")));
                return;
            }
            worker_shared.lock().stats.driver_state = DriverState::Running;
            if ready_tx.send(Ok(())).is_err() {
                let _ = driver.stop();
                return;
            }

            run_worker(&mut driver, &worker_shared, config.frame_interval);
            let stop_result = driver.stop();
            let mut state = worker_shared.lock();
            state.stats.driver_state = DriverState::Stopped;
            if let Err(error) = stop_result {
                state.stats.last_error = Some(format!("driver stop failed: {error:?}"));
                state.stats.send_errors = state.stats.send_errors.saturating_add(1);
            }
        }).map_err(|error| SchedulerError::DriverStart(error.to_string()))?;

        match ready_rx.recv() {
            Ok(Ok(())) => Ok(Self { handle: SchedulerHandle { shared }, worker: Some(worker) }),
            Ok(Err(error)) => { let _ = worker.join(); Err(SchedulerError::DriverStart(error)) }
            Err(_) => { let _ = worker.join(); Err(SchedulerError::DriverStart("output worker exited during startup".into())) }
        }
    }

    pub fn handle(&self) -> SchedulerHandle { self.handle.clone() }
    pub fn stats(&self) -> SchedulerStats { self.handle.stats() }

    /// Snapshot the latest complete frame currently held for each active universe.
    pub fn snapshot_frames(&self) -> BTreeMap<UniverseId, DmxFrame> {
        self.handle.snapshot_frames()
    }
    pub fn shutdown(mut self) -> Result<(), SchedulerError> { self.stop_and_join() }

    fn stop_and_join(&mut self) -> Result<(), SchedulerError> {
        {
            let mut state = self.handle.shared.lock();
            state.shutdown = true;
            self.handle.shared.changed.notify_all();
        }
        if let Some(worker) = self.worker.take() {
            worker.join().map_err(|_| SchedulerError::WorkerPanicked)?;
        }
        Ok(())
    }
}

impl Drop for OutputScheduler {
    fn drop(&mut self) { let _ = self.stop_and_join(); }
}

fn run_worker<D: OutputDriver>(driver: &mut D, shared: &Shared, frame_interval: Duration) {
    let mut next_tick = Instant::now() + frame_interval;
    loop {
        let frames = {
            let mut state = shared.lock();
            while !state.shutdown {
                let now = Instant::now();
                if now >= next_tick { break; }
                let wait = next_tick.saturating_duration_since(now);
                state = match shared.changed.wait_timeout(state, wait) {
                    Ok((guard, _)) => guard,
                    Err(poisoned) => poisoned.into_inner().0,
                };
            }
            if state.shutdown { break; }
            for (universe, frame) in std::mem::take(&mut state.pending) {
                state.active.insert(universe, frame);
            }
            state.stats.active_universes = state.active.len();
            state.stats.ticks = state.stats.ticks.saturating_add(1);
            state.active.iter().map(|(id, frame)| (*id, frame.clone())).collect::<Vec<_>>()
        };

        // A failure for one universe is recorded without skipping other universes.
        for (universe, frame) in frames {
            match driver.submit_frame(universe, frame) {
                Ok(()) => {
                    let mut state = shared.lock();
                    state.stats.frames_sent = state.stats.frames_sent.saturating_add(1);
                    let health = driver.health();
                    if health.state == DriverState::Running {
                        state.stats.driver_state = DriverState::Running;
                        if health.last_error.is_none() {
                            state.stats.last_error = None;
                        }
                    }
                    let item = state.stats.per_universe.entry(universe).or_default();
                    item.frames_sent = item.frames_sent.saturating_add(1);
                    item.last_error = None;
                }
                Err(error) => {
                    let mut state = shared.lock();
                    let message = format!("universe {} output failed: {error:?}", universe.0);
                    state.stats.send_errors = state.stats.send_errors.saturating_add(1);
                    state.stats.last_error = Some(message.clone());
                    let item = state.stats.per_universe.entry(universe).or_default();
                    item.send_errors = item.send_errors.saturating_add(1);
                    item.last_error = Some(message);
                    if driver.health().state == DriverState::Faulted {
                        state.stats.driver_state = DriverState::Faulted;
                    }
                }
            }
        }

        let now = Instant::now();
        next_tick += frame_interval;
        if next_tick <= now { next_tick = now + frame_interval; }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use open_dmx_output_api::{DriverCapabilities, DriverHealth, OutputError, UniverseLimit};
    use std::sync::mpsc;

    struct TestDriver { sent: mpsc::Sender<UniverseId>, running: bool }
    impl OutputDriver for TestDriver {
        fn capabilities(&self) -> DriverCapabilities {
            DriverCapabilities { output: true, input: false, rdm: false, universe_limit: UniverseLimit::Unbounded }
        }
        fn start(&mut self) -> Result<(), OutputError> { self.running = true; Ok(()) }
        fn submit_frame(&mut self, universe: UniverseId, _frame: DmxFrame) -> Result<(), OutputError> {
            if !self.running { return Err(OutputError::NotRunning); }
            let _ = self.sent.send(universe);
            Ok(())
        }
        fn health(&self) -> DriverHealth {
            DriverHealth { state: if self.running { DriverState::Running } else { DriverState::Stopped }, last_error: None }
        }
        fn stop(&mut self) -> Result<(), OutputError> { self.running = false; Ok(()) }
    }

    #[test]
    fn rejects_invalid_scheduler_configuration() {
        let config = SchedulerConfig { frame_interval: Duration::from_millis(10), max_universes: 16 };
        assert!(matches!(config.validate(), Err(SchedulerError::InvalidConfiguration(_))));
    }

    #[test]
    fn coalesces_latest_frame_and_bounds_universe_count() {
        let (tx, _rx) = mpsc::channel();
        let scheduler = OutputScheduler::start(TestDriver { sent: tx, running: false },
            SchedulerConfig { frame_interval: Duration::from_millis(23), max_universes: 2 }).unwrap();
        let handle = scheduler.handle();
        let mut first = DmxFrame::new(); first.set(1, 10).unwrap();
        let mut latest = DmxFrame::new(); latest.set(1, 200).unwrap();
        handle.submit_frame(UniverseId(1), first).unwrap();
        handle.submit_frame(UniverseId(1), latest).unwrap();
        handle.submit_frame(UniverseId(2), DmxFrame::new()).unwrap();
        assert_eq!(handle.submit_frame(UniverseId(3), DmxFrame::new()), Err(SchedulerError::QueueFull { limit: 2 }));
        let stats = handle.stats();
        assert_eq!(stats.frames_received, 3);
        assert_eq!(stats.frames_coalesced, 1);
        assert_eq!(stats.frames_rejected, 1);
        scheduler.shutdown().unwrap();
    }

    #[test]
    fn sends_multiple_universes_from_the_dedicated_worker() {
        let (tx, rx) = mpsc::channel();
        let scheduler = OutputScheduler::start(TestDriver { sent: tx, running: false },
            SchedulerConfig { frame_interval: Duration::from_millis(23), max_universes: 16 }).unwrap();
        let handle = scheduler.handle();
        for id in 1..=8 { handle.submit_frame(UniverseId(id), DmxFrame::new()).unwrap(); }
        let mut observed = std::collections::BTreeSet::new();
        for _ in 0..8 {
            if let Ok(id) = rx.recv_timeout(Duration::from_secs(2)) { observed.insert(id); }
        }
        assert_eq!(observed.len(), 8);
        scheduler.shutdown().unwrap();
    }

    #[test]
    fn batch_submission_rejects_atomically_when_capacity_is_insufficient() {
        let (tx, _rx) = mpsc::channel();
        let scheduler = OutputScheduler::start(
            TestDriver { sent: tx, running: false },
            SchedulerConfig { frame_interval: Duration::from_millis(23), max_universes: 1 },
        ).unwrap();
        let handle = scheduler.handle();
        let mut batch = BTreeMap::new();
        batch.insert(UniverseId(1), DmxFrame::new());
        batch.insert(UniverseId(2), DmxFrame::new());

        assert_eq!(
            handle.submit_frames(batch),
            Err(SchedulerError::QueueFull { limit: 1 })
        );
        let stats = handle.stats();
        assert_eq!(stats.frames_received, 0);
        assert_eq!(stats.frames_rejected, 2);

        handle.submit_frame(UniverseId(1), DmxFrame::new()).unwrap();
        assert_eq!(handle.stats().frames_received, 1);
        scheduler.shutdown().unwrap();
    }

    #[test]
    fn batch_submission_coalesces_pending_frames_per_universe() {
        let (tx, _rx) = mpsc::channel();
        let scheduler = OutputScheduler::start(
            TestDriver { sent: tx, running: false },
            SchedulerConfig { frame_interval: Duration::from_millis(100), max_universes: 4 },
        ).unwrap();
        let handle = scheduler.handle();
        let mut first = BTreeMap::new();
        first.insert(UniverseId(1), DmxFrame::new());
        first.insert(UniverseId(2), DmxFrame::new());
        handle.submit_frames(first).unwrap();

        let mut latest = BTreeMap::new();
        latest.insert(UniverseId(1), DmxFrame::new());
        handle.submit_frames(latest).unwrap();
        let stats = handle.stats();
        assert_eq!(stats.frames_received, 3);
        assert_eq!(stats.frames_coalesced, 1);
        scheduler.shutdown().unwrap();
    }

    struct OneUniverseFails;
    impl OutputDriver for OneUniverseFails {
        fn capabilities(&self) -> DriverCapabilities {
            DriverCapabilities { output: true, input: false, rdm: false, universe_limit: UniverseLimit::Unbounded }
        }
        fn start(&mut self) -> Result<(), OutputError> { Ok(()) }
        fn submit_frame(&mut self, universe: UniverseId, _frame: DmxFrame) -> Result<(), OutputError> {
            if universe == UniverseId(2) { Err(OutputError::DriverFault("injected failure".into())) } else { Ok(()) }
        }
        fn health(&self) -> DriverHealth {
            DriverHealth { state: DriverState::Running, last_error: None }
        }
        fn stop(&mut self) -> Result<(), OutputError> { Ok(()) }
    }

    #[test]
    fn one_universe_failure_does_not_block_other_universes() {
        let scheduler = OutputScheduler::start(
            OneUniverseFails,
            SchedulerConfig { frame_interval: Duration::from_millis(23), max_universes: 2 },
        ).unwrap();
        let handle = scheduler.handle();
        handle.submit_frame(UniverseId(1), DmxFrame::new()).unwrap();
        handle.submit_frame(UniverseId(2), DmxFrame::new()).unwrap();

        // Wait for observable driver activity instead of assuming that a
        // fixed sleep is enough on every CI runner (especially loaded macOS
        // hosts). The deadline keeps the test bounded and reports a useful
        // failure if the worker never processes the submitted batch.
        let deadline = Instant::now() + Duration::from_secs(2);
        let stats = loop {
            let stats = handle.stats();
            let first_sent = stats.per_universe.get(&UniverseId(1))
                .is_some_and(|item| item.frames_sent > 0);
            let second_failed = stats.per_universe.get(&UniverseId(2))
                .is_some_and(|item| item.send_errors > 0);
            if first_sent && second_failed { break stats; }
            assert!(Instant::now() < deadline,
                "scheduler did not record independent success/failure before timeout: {stats:?}");
            thread::sleep(Duration::from_millis(5));
        };
        assert!(stats.per_universe.get(&UniverseId(1)).unwrap().frames_sent > 0);
        assert!(stats.per_universe.get(&UniverseId(2)).unwrap().send_errors > 0);
        scheduler.shutdown().unwrap();
    }
}
