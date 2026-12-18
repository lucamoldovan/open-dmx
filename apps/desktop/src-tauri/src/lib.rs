use std::sync::Mutex;

use open_dmx_domain::{DmxFrame, UniverseId, DMX_SLOTS_PER_UNIVERSE};
use open_dmx_output_scheduler::{OutputScheduler, SchedulerConfig, SchedulerStats};
use open_dmx_output_virtual::VirtualOutput;
use serde::Serialize;
use tauri::State;

#[derive(Default)]
struct AppState {
    output: Mutex<Option<OutputScheduler>>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct RuntimeStatus {
    application: &'static str,
    version: &'static str,
    phase: &'static str,
    output_ready: bool,
    output_mode: &'static str,
    universes: usize,
}

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
struct OutputStatus {
    running: bool,
    frames_received: u64,
    frames_coalesced: u64,
    frames_rejected: u64,
    frames_sent: u64,
    send_errors: u64,
    ticks: u64,
    active_universes: usize,
    last_error: Option<String>,
}

impl OutputStatus {
    fn from_stats(stats: SchedulerStats) -> Self {
        Self {
            running: true,
            frames_received: stats.frames_received,
            frames_coalesced: stats.frames_coalesced,
            frames_rejected: stats.frames_rejected,
            frames_sent: stats.frames_sent,
            send_errors: stats.send_errors,
            ticks: stats.ticks,
            active_universes: stats.active_universes,
            last_error: stats.last_error,
        }
    }
}

#[tauri::command]
fn get_runtime_status(state: State<'_, AppState>) -> RuntimeStatus {
    let output = state.output.lock().ok();
    let stats = output.as_ref().and_then(|guard| guard.as_ref()).map(OutputScheduler::stats);
    RuntimeStatus {
        application: "Open DMX",
        version: env!("CARGO_PKG_VERSION"),
        phase: if stats.is_some() { "Virtual output scheduler active" } else { "Native application layer initialized" },
        output_ready: stats.is_some(),
        output_mode: if stats.is_some() { "virtual-test" } else { "not-configured" },
        universes: stats.map(|value| value.active_universes).unwrap_or(0),
    }
}

#[tauri::command]
fn start_virtual_output(state: State<'_, AppState>) -> Result<OutputStatus, String> {
    let mut output = state.output.lock().map_err(|_| "output state lock is poisoned".to_string())?;
    if output.is_some() {
        return Err("An output backend is already running".into());
    }
    let scheduler = OutputScheduler::start(VirtualOutput::new(), SchedulerConfig::default())
        .map_err(|error| format!("{error:?}"))?;
    let status = OutputStatus::from_stats(scheduler.stats());
    *output = Some(scheduler);
    Ok(status)
}

#[tauri::command]
fn submit_virtual_dmx(
    state: State<'_, AppState>,
    universe: u32,
    slots: Vec<u8>,
) -> Result<(), String> {
    if slots.len() != DMX_SLOTS_PER_UNIVERSE {
        return Err(format!("A DMX frame must contain exactly {DMX_SLOTS_PER_UNIVERSE} slots"));
    }
    let slots: [u8; DMX_SLOTS_PER_UNIVERSE] = slots.try_into()
        .map_err(|_| "invalid DMX frame length".to_string())?;
    let frame = DmxFrame::from_slots(slots);
    let output = state.output.lock().map_err(|_| "output state lock is poisoned".to_string())?;
    let scheduler = output.as_ref().ok_or_else(|| "Virtual output is not running".to_string())?;
    scheduler.handle().submit_frame(UniverseId(universe), frame)
        .map_err(|error| format!("{error:?}"))
}

#[tauri::command]
fn get_output_status(state: State<'_, AppState>) -> OutputStatus {
    state.output.lock().ok()
        .and_then(|output| output.as_ref().map(|scheduler| OutputStatus::from_stats(scheduler.stats())))
        .unwrap_or_default()
}

#[tauri::command]
fn stop_output(state: State<'_, AppState>) -> Result<(), String> {
    let scheduler = state.output.lock()
        .map_err(|_| "output state lock is poisoned".to_string())?
        .take();
    if let Some(scheduler) = scheduler {
        scheduler.shutdown().map_err(|error| format!("{error:?}"))?;
    }
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![
            get_runtime_status,
            start_virtual_output,
            submit_virtual_dmx,
            get_output_status,
            stop_output
        ])
        .run(tauri::generate_context!())
        .expect("error while running Open DMX");
}
