//! Virtual multi-universe scheduler throughput harness.
//!
//! Run with: cargo run -p open-dmx-output-scheduler --example multi_universe_benchmark -- 8 16 32 64

use std::{env, thread, time::{Duration, Instant}};

use open_dmx_domain::{DmxFrame, UniverseId};
use open_dmx_output_scheduler::{OutputScheduler, SchedulerConfig};
use open_dmx_output_virtual::VirtualOutput;

fn main() {
    let requested = env::args().skip(1)
        .filter_map(|value| value.parse::<usize>().ok())
        .collect::<Vec<_>>();
    let counts = if requested.is_empty() { vec![8, 16, 32, 64] } else { requested };

    for count in counts {
        if count == 0 {
            eprintln!("Skipping zero-universe test point");
            continue;
        }

        let scheduler = OutputScheduler::start(
            VirtualOutput::new(),
            SchedulerConfig {
                frame_interval: Duration::from_millis(25),
                max_universes: count,
            },
        ).expect("virtual scheduler should start");
        let handle = scheduler.handle();

        for id in 1..=count as u32 {
            let mut frame = DmxFrame::new();
            frame.set(1, (id % 256) as u8).expect("DMX address 1 is valid");
            handle.submit_frame(UniverseId(id), frame).expect("universe fits configured capacity");
        }

        let started = Instant::now();
        thread::sleep(Duration::from_secs(3));
        let elapsed = started.elapsed();
        let stats = scheduler.stats();
        scheduler.shutdown().expect("virtual scheduler should stop");

        let rate = stats.frames_sent as f64 / elapsed.as_secs_f64();
        println!(
            "{count:>3} universes | {:>5} ticks | {:>8} frames | {:>9.1} universe-frames/s | {} errors",
            stats.ticks, stats.frames_sent, rate, stats.send_errors
        );
    }
}
