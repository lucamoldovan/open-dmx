//! In-memory output backend used for development and deterministic tests.
//! It stores the latest complete frame per application universe identity.

use std::collections::BTreeMap;

use open_dmx_domain::{DmxFrame, UniverseId};
use open_dmx_output_api::{
    DriverCapabilities, DriverHealth, DriverState, OutputDriver, OutputError, UniverseLimit,
};

#[derive(Debug, Default)]
pub struct VirtualOutput {
    state: DriverStateHolder,
    latest_frames: BTreeMap<UniverseId, DmxFrame>,
    submitted_frames: u64,
}

#[derive(Debug, Default)]
struct DriverStateHolder {
    running: bool,
    last_error: Option<String>,
}

impl VirtualOutput {
    pub fn new() -> Self { Self::default() }

    pub fn latest_frame(&self, universe: UniverseId) -> Option<&DmxFrame> {
        self.latest_frames.get(&universe)
    }

    pub fn configured_universes(&self) -> usize { self.latest_frames.len() }

    pub fn submitted_frames(&self) -> u64 { self.submitted_frames }
}

impl OutputDriver for VirtualOutput {
    fn capabilities(&self) -> DriverCapabilities {
        DriverCapabilities {
            output: true,
            input: false,
            rdm: false,
            universe_limit: UniverseLimit::Unbounded,
        }
    }

    fn start(&mut self) -> Result<(), OutputError> {
        if self.state.running { return Err(OutputError::AlreadyRunning); }
        self.state.running = true;
        self.state.last_error = None;
        Ok(())
    }

    fn submit_frame(&mut self, universe: UniverseId, frame: DmxFrame) -> Result<(), OutputError> {
        if !self.state.running { return Err(OutputError::NotRunning); }
        self.latest_frames.insert(universe, frame);
        self.submitted_frames = self.submitted_frames.saturating_add(1);
        Ok(())
    }

    fn health(&self) -> DriverHealth {
        DriverHealth {
            state: if self.state.running { DriverState::Running } else { DriverState::Stopped },
            last_error: self.state.last_error.clone(),
        }
    }

    fn stop(&mut self) -> Result<(), OutputError> {
        self.state.running = false;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_frames_before_start() {
        let mut output = VirtualOutput::new();
        assert_eq!(
            output.submit_frame(UniverseId(1), DmxFrame::new()),
            Err(OutputError::NotRunning)
        );
    }

    #[test]
    fn reports_virtual_backend_capabilities_explicitly() {
        let output = VirtualOutput::new();
        let capabilities = output.capabilities();
        assert!(capabilities.output);
        assert!(!capabilities.input);
        assert!(!capabilities.rdm);
        assert_eq!(capabilities.universe_limit, UniverseLimit::Unbounded);
    }

    #[test]
    fn supports_more_than_four_independent_universes() {
        let mut output = VirtualOutput::new();
        output.start().unwrap();

        for id in 1..=16 {
            let mut frame = DmxFrame::new();
            frame.set(1, id as u8).unwrap();
            output.submit_frame(UniverseId(id), frame).unwrap();
        }

        assert_eq!(output.configured_universes(), 16);
        assert_eq!(output.latest_frame(UniverseId(1)).unwrap().get(1), Some(1));
        assert_eq!(output.latest_frame(UniverseId(16)).unwrap().get(1), Some(16));
        assert_eq!(output.submitted_frames(), 16);
    }

    #[test]
    fn newer_frame_replaces_old_frame_for_same_universe() {
        let mut output = VirtualOutput::new();
        output.start().unwrap();

        let mut first = DmxFrame::new();
        first.set(10, 40).unwrap();
        output.submit_frame(UniverseId(3), first).unwrap();

        let mut second = DmxFrame::new();
        second.set(10, 220).unwrap();
        output.submit_frame(UniverseId(3), second).unwrap();

        assert_eq!(output.configured_universes(), 1);
        assert_eq!(output.latest_frame(UniverseId(3)).unwrap().get(10), Some(220));
        assert_eq!(output.submitted_frames(), 2);
    }
}
