use serde::Serialize;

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

#[tauri::command]
fn get_runtime_status() -> RuntimeStatus {
    RuntimeStatus {
        application: "Open DMX",
        version: env!("CARGO_PKG_VERSION"),
        phase: "Native application layer initialized",
        output_ready: false,
        output_mode: "not-configured",
        universes: 0,
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![get_runtime_status])
        .run(tauri::generate_context!())
        .expect("error while running Open DMX");
}
