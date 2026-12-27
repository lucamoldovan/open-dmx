use std::{collections::BTreeMap, fs, io::{Cursor, Write}, net::{Ipv4Addr, SocketAddr}, path::Path, sync::Mutex};

use open_dmx_domain::{DmxFrame, EffectDefinition, FixturePatch, FixtureProfile, UniverseId, DMX_SLOTS_PER_UNIVERSE};
use open_dmx_engine::{compile_universe_frames, evaluate_effect_controls, merge_fixture_control_layers, ControlLayer, FixtureControl, MergeMode};
use open_dmx_project::{load_project, save_project_atomic, ProjectDocument};
use open_dmx_fixture_import::{import_gdtf, GdtfImportResult};
use open_dmx_output_artnet::{discover_artnet_nodes, ArtNetConfig, ArtNetDiscoveryConfig, ArtNetOutput, ArtNetNode};
use open_dmx_output_sacn::{SacnConfig, SacnOutput};
use open_dmx_network_interfaces::{list_local_network_interfaces, LocalNetworkInterface};
use open_dmx_output_scheduler::{OutputScheduler, SchedulerConfig, SchedulerStats};
use open_dmx_output_virtual::VirtualOutput;
use open_dmx_output_enttec_pro::{EnttecProConfig, EnttecProOutput};
use serde::{Deserialize, Serialize};
use tauri::{Manager, State};
use uuid::Uuid;

#[derive(Default)]
struct AppState { output: Mutex<Option<ActiveOutput>> }
struct ActiveOutput { scheduler: OutputScheduler, mode: &'static str }

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct UniverseMapping { application_universe: u32, protocol_universe: u16 }

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct RuntimeStatus {
    application: &'static str, version: &'static str, phase: &'static str,
    core_ready: bool, output_ready: bool, output_mode: &'static str, universes: usize,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct UniverseOutputStatus {
    universe: u32,
    frames_sent: u64,
    send_errors: u64,
    last_error: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct RenderedUniverseFrame {
    universe: u32,
    slots: Vec<u8>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct OutputStatus {
    running: bool,
    driver_state: String,
    backend: String,
    frames_received: u64,
    frames_coalesced: u64,
    frames_rejected: u64,
    frames_sent: u64,
    send_errors: u64,
    ticks: u64,
    active_universes: usize,
    last_error: Option<String>,
    per_universe: Vec<UniverseOutputStatus>,
}

impl Default for OutputStatus {
    fn default() -> Self {
        Self {
            running: false, driver_state: "stopped".into(), backend: "not-configured".into(),
            frames_received: 0, frames_coalesced: 0, frames_rejected: 0,
            frames_sent: 0, send_errors: 0, ticks: 0, active_universes: 0,
            last_error: None, per_universe: Vec::new(),
        }
    }
}

impl OutputStatus {
    fn from_stats(stats: SchedulerStats, backend: &str) -> Self {
        let per_universe = stats.per_universe.iter().map(|(universe, item)| UniverseOutputStatus {
            universe: universe.0,
            frames_sent: item.frames_sent,
            send_errors: item.send_errors,
            last_error: item.last_error.clone(),
        }).collect();
        Self {
            running: true, driver_state: format!("{:?}", stats.driver_state).to_ascii_lowercase(), backend: backend.into(),
            frames_received: stats.frames_received,
            frames_coalesced: stats.frames_coalesced,
            frames_rejected: stats.frames_rejected,
            frames_sent: stats.frames_sent,
            send_errors: stats.send_errors,
            ticks: stats.ticks,
            active_universes: stats.active_universes,
            last_error: stats.last_error,
            per_universe,
        }
    }
}

fn install_output(
    state: &AppState,
    driver: impl open_dmx_output_api::OutputDriver + Send + 'static,
    mode: &'static str,
) -> Result<OutputStatus, String> {
    let mut output = state.output.lock().map_err(|_| "output state lock is poisoned".to_string())?;
    if output.is_some() {
        return Err("An output backend is already running. Stop it before changing backend.".into());
    }
    let scheduler = OutputScheduler::start(driver, SchedulerConfig::default())
        .map_err(|error| format!("{error:?}"))?;
    let status = OutputStatus::from_stats(scheduler.stats(), mode);
    *output = Some(ActiveOutput { scheduler, mode });
    Ok(status)
}

fn build_universe_map(mappings: Vec<UniverseMapping>) -> Result<BTreeMap<UniverseId, u16>, String> {
    if mappings.is_empty() { return Err("At least one application-to-protocol universe mapping is required".into()); }
    let mut result = BTreeMap::new();
    for mapping in mappings {
        if mapping.application_universe == 0 { return Err("Application universe IDs start at 1".into()); }
        if result.insert(UniverseId(mapping.application_universe), mapping.protocol_universe).is_some() {
            return Err(format!("Application universe {} is mapped more than once", mapping.application_universe));
        }
    }
    Ok(result)
}

#[tauri::command]
fn get_runtime_status(state: State<'_, AppState>) -> RuntimeStatus {
    let active = state.output.lock().ok()
        .and_then(|output| output.as_ref().map(|active| (active.scheduler.stats(), active.mode)));
    let (output_ready, output_mode, universes) = match active {
        Some((stats, mode)) => (true, mode, stats.active_universes),
        None => (false, "not-configured", 0),
    };
    RuntimeStatus {
        application: "Open DMX", version: env!("CARGO_PKG_VERSION"),
        phase: if output_ready { "Output backend active" } else { "Native application layer initialized" },
        core_ready: true, output_ready, output_mode, universes,
    }
}

#[tauri::command]
fn start_virtual_output(state: State<'_, AppState>) -> Result<OutputStatus, String> {
    install_output(&state, VirtualOutput::new(), "virtual")
}

#[tauri::command]
fn start_artnet_output(
    state: State<'_, AppState>,
    target: String,
    mappings: Vec<UniverseMapping>,
    use_sequence: bool,
    confirmed_network_output: bool,
) -> Result<OutputStatus, String> {
    if !confirmed_network_output {
        return Err("Explicit confirmation is required before starting network output".into());
    }
    let target: SocketAddr = target.parse().map_err(|error| format!("Invalid Art-Net target address: {error}"))?;
    let config = ArtNetConfig {
        target, universe_map: build_universe_map(mappings)?,
        physical: 0, use_sequence,
    };
    let driver = ArtNetOutput::new(config).map_err(|error| format!("Invalid Art-Net configuration: {error}"))?;
    install_output(&state, driver, "artnet-unicast")
}


fn load_or_create_sacn_cid(config_dir: &Path) -> Result<Uuid, String> {
    fs::create_dir_all(config_dir)
        .map_err(|error| format!("Could not create application config directory: {error}"))?;
    let path = config_dir.join("sacn-cid.txt");

    match fs::read_to_string(&path) {
        Ok(value) => Uuid::parse_str(value.trim())
            .map_err(|error| format!("Stored sACN source CID is invalid at {}: {error}", path.display())),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            let cid = Uuid::new_v4();
            let mut temporary = tempfile::NamedTempFile::new_in(config_dir)
                .map_err(|error| format!("Could not create temporary sACN identity file: {error}"))?;
            temporary.write_all(cid.to_string().as_bytes())
                .map_err(|error| format!("Could not write sACN source CID: {error}"))?;
            temporary.as_file().sync_all()
                .map_err(|error| format!("Could not sync sACN source CID: {error}"))?;
            temporary.persist_noclobber(&path)
                .map_err(|error| format!("Could not persist sACN source CID: {}", error.error))?;
            Ok(cid)
        }
        Err(error) => Err(format!("Could not read sACN source CID at {}: {error}", path.display())),
    }
}

#[tauri::command]
fn start_sacn_output(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    source_name: String,
    interface_ip: Option<String>,
    mappings: Vec<UniverseMapping>,
    priority: u8,
    preview_data: bool,
    confirmed_network_output: bool,
) -> Result<OutputStatus, String> {
    if !confirmed_network_output {
        return Err("Explicit confirmation is required before starting network output".into());
    }
    let interface_ip = interface_ip.map(|value| value.parse::<Ipv4Addr>()
        .map_err(|error| format!("Invalid sACN interface IPv4 address: {error}")))
        .transpose()?;
    let cid = load_or_create_sacn_cid(&app.path().app_config_dir()
        .map_err(|error| format!("Could not resolve application config directory: {error}"))?)?;
    let config = SacnConfig {
        source_name, cid, interface_ip, universe_map: build_universe_map(mappings)?,
        priority, preview_data,
    };
    let driver = SacnOutput::new(config).map_err(|error| format!("Invalid sACN configuration: {error}"))?;
    install_output(&state, driver, "sacn-e1.31")
}



#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct NetworkIpv4AddressResponse {
    ip: String,
    netmask: String,
    broadcast: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct NetworkInterfaceResponse {
    name: String,
    index: Option<u32>,
    ipv4_addresses: Vec<NetworkIpv4AddressResponse>,
    is_loopback: bool,
    is_up: bool,
    is_point_to_point: bool,
    mac_address: Option<String>,
}

#[tauri::command]
fn list_network_interfaces() -> Result<Vec<NetworkInterfaceResponse>, String> {
    list_local_network_interfaces()
        .map(|interfaces| interfaces.into_iter().map(|interface| NetworkInterfaceResponse {
            name: interface.name,
            index: interface.index,
            ipv4_addresses: interface.ipv4_addresses.into_iter().map(|address| NetworkIpv4AddressResponse {
                ip: address.ip.to_string(),
                netmask: address.netmask.to_string(),
                broadcast: address.broadcast.map(|value| value.to_string()),
            }).collect(),
            is_loopback: interface.is_loopback,
            is_up: interface.is_up,
            is_point_to_point: interface.is_point_to_point,
            mac_address: interface.mac_address,
        }).collect())
}


fn resolve_artnet_broadcast(
    interface_ip: Ipv4Addr,
    requested_broadcast: Option<&str>,
    interfaces: &[LocalNetworkInterface],
) -> Result<Ipv4Addr, String> {
    let interface = interfaces.iter()
        .find(|interface| {
            interface.is_up
                && !interface.is_loopback
                && !interface.is_point_to_point
                && interface.ipv4_addresses.iter().any(|address| address.ip == interface_ip)
        })
        .ok_or_else(|| format!("IPv4 address {interface_ip} is not assigned to an active non-loopback interface"))?;
    let address = interface.ipv4_addresses.iter()
        .find(|address| address.ip == interface_ip)
        .ok_or_else(|| format!("IPv4 address {interface_ip} was not found on the selected interface"))?;
    let detected = address.broadcast.ok_or_else(|| format!(
        "Interface {} has no directed-broadcast address for {interface_ip}; point-to-point or /31-/32 interfaces cannot be used for ArtPoll broadcast",
        interface.name
    ))?;
    if let Some(requested) = requested_broadcast {
        let requested = requested.parse::<Ipv4Addr>()
            .map_err(|error| format!("Invalid broadcast IPv4 address: {error}"))?;
        // The global limited broadcast is a valid explicit ArtPoll target.
        // Any other override must match the selected interface's subnet.
        if requested != detected && requested != Ipv4Addr::BROADCAST {
            return Err(format!(
                "Broadcast address {requested} does not match the selected interface's detected broadcast {detected}"
            ));
        }
        return Ok(requested);
    }
    Ok(detected)
}


fn validate_artnet_discovery_interface(
    interface_ip: Ipv4Addr,
    broadcast_ip: Ipv4Addr,
    interfaces: &[LocalNetworkInterface],
) -> Result<(), String> {
    let selected = interfaces.iter().find(|interface| {
        interface.is_up
            && !interface.is_loopback
            && !interface.is_point_to_point
            && interface.ipv4_addresses.iter().any(|address| address.ip == interface_ip)
    }).ok_or_else(|| format!(
        "IPv4 address {interface_ip} is not on an active broadcast-capable interface"
    ))?;

    let address = selected.ipv4_addresses.iter()
        .find(|address| address.ip == interface_ip)
        .ok_or_else(|| format!("IPv4 address {interface_ip} disappeared from the selected interface"))?;
    let detected_broadcast = address.broadcast.ok_or_else(|| format!(
        "Interface {} does not support IPv4 broadcast for {interface_ip}",
        selected.name
    ))?;
    if broadcast_ip != detected_broadcast && broadcast_ip != Ipv4Addr::BROADCAST {
        return Err(format!(
            "Broadcast address {broadcast_ip} does not match the OS-reported broadcast for {interface_ip}"
        ));
    }
    Ok(())
}

#[tauri::command]
fn discover_artnet(
    interface_ip: String,
    broadcast_ip: Option<String>,
    timeout_ms: u64,
) -> Result<Vec<ArtNetNode>, String> {
    let interface_ip: Ipv4Addr = interface_ip
        .parse()
        .map_err(|error| format!("Invalid interface IPv4 address: {error}"))?;
    let interfaces = list_local_network_interfaces()?;
    let broadcast_ip = resolve_artnet_broadcast(interface_ip, broadcast_ip.as_deref(), &interfaces)?;
    validate_artnet_discovery_interface(interface_ip, broadcast_ip, &interfaces)?;
    let config = ArtNetDiscoveryConfig {
        interface_ip,
        broadcast_ip,
        timeout: std::time::Duration::from_millis(timeout_ms),
    };
    discover_artnet_nodes(config).map_err(|error| format!("{error:?}"))
}

fn ensure_virtual_replay_backend(mode: &str) -> Result<(), String> {
    if mode == "virtual" {
        Ok(())
    } else {
        Err("Recorded replay is restricted to the Virtual output backend".into())
    }
}

#[tauri::command]
fn submit_virtual_replay_frame(state: State<'_, AppState>, universe: u32, slots: Vec<u8>) -> Result<(), String> {
    if slots.len() != DMX_SLOTS_PER_UNIVERSE {
        return Err(format!("A DMX frame must contain exactly {} slots", DMX_SLOTS_PER_UNIVERSE));
    }
    if universe == 0 { return Err("Application universe IDs start at 1".into()); }
    let slots: [u8; DMX_SLOTS_PER_UNIVERSE] = slots.try_into()
        .map_err(|_| "invalid DMX frame length".to_string())?;
    let frame = DmxFrame::from_slots(slots);
    let output = state.output.lock().map_err(|_| "output state lock is poisoned".to_string())?;
    let active = output.as_ref().ok_or_else(|| "No output backend is running".to_string())?;
    ensure_virtual_replay_backend(active.mode)?;
    active.scheduler.handle().submit_frame(UniverseId(universe), frame)
        .map_err(|error| format!("{:?}", error))
}
#[tauri::command]
fn submit_dmx_frame(state: State<'_, AppState>, universe: u32, slots: Vec<u8>) -> Result<(), String> {
    if slots.len() != DMX_SLOTS_PER_UNIVERSE {
        return Err(format!("A DMX frame must contain exactly {DMX_SLOTS_PER_UNIVERSE} slots"));
    }
    if universe == 0 { return Err("Application universe IDs start at 1".into()); }
    let slots: [u8; DMX_SLOTS_PER_UNIVERSE] = slots.try_into()
        .map_err(|_| "invalid DMX frame length".to_string())?;
    let frame = DmxFrame::from_slots(slots);
    let output = state.output.lock().map_err(|_| "output state lock is poisoned".to_string())?;
    let active = output.as_ref().ok_or_else(|| "No output backend is running".to_string())?;
    active.scheduler.handle().submit_frame(UniverseId(universe), frame)
        .map_err(|error| format!("{error:?}"))
}



#[tauri::command]
fn render_fixture_controls(
    profiles: Vec<FixtureProfile>,
    patches: Vec<FixturePatch>,
    controls: Vec<FixtureControl>,
) -> Result<Vec<RenderedUniverseFrame>, String> {
    let frames = compile_universe_frames(&profiles, &patches, &controls)
        .map_err(|error| format!("Fixture rendering failed: {error:?}"))?;
    Ok(frames.into_iter().map(|(universe, frame)| RenderedUniverseFrame {
        universe: universe.0,
        slots: frame.slots().to_vec(),
    }).collect())
}

#[tauri::command]
fn render_and_submit_fixture_controls(
    state: State<'_, AppState>,
    profiles: Vec<FixtureProfile>,
    patches: Vec<FixturePatch>,
    controls: Vec<FixtureControl>,
) -> Result<Vec<u32>, String> {
    let frames = compile_universe_frames(&profiles, &patches, &controls)
        .map_err(|error| format!("Fixture rendering failed: {error:?}"))?;
    let universes = frames.keys().map(|universe| universe.0).collect::<Vec<_>>();
    let output = state.output.lock().map_err(|_| "output state lock is poisoned".to_string())?;
    let active = output.as_ref().ok_or_else(|| "No output backend is running".to_string())?;
    active.scheduler.handle().submit_frames(frames)
        .map_err(|error| format!("Could not queue rendered universe frames: {error:?}"))?;
    Ok(universes)
}



#[tauri::command]
fn render_and_submit_effect_controls(
    state: State<'_, AppState>,
    profiles: Vec<FixtureProfile>,
    patches: Vec<FixturePatch>,
    controls: Vec<FixtureControl>,
    effects: Vec<EffectDefinition>,
    elapsed_seconds: f64,
) -> Result<Vec<u32>, String> {
    if !elapsed_seconds.is_finite() || elapsed_seconds < 0.0 {
        return Err("Effect elapsed time must be finite and non-negative".into());
    }
    let effect_controls = evaluate_effect_controls(&profiles, &patches, &effects, elapsed_seconds)
        .map_err(|error| format!("Effect evaluation failed: {error:?}"))?;
    let merged = merge_fixture_control_layers(
        &[
            ControlLayer { priority: 100, order: 0, controls },
            ControlLayer { priority: 110, order: 1, controls: effect_controls },
        ],
        MergeMode::LatestTakesPrecedence,
    ).map_err(|error| format!("Effect layer merge failed: {error:?}"))?;
    let frames = compile_universe_frames(&profiles, &patches, &merged)
        .map_err(|error| format!("Effect frame rendering failed: {error:?}"))?;
    let universes = frames.keys().map(|universe| universe.0).collect::<Vec<_>>();
    let output = state.output.lock().map_err(|_| "output state lock is poisoned".to_string())?;
    let active = output.as_ref().ok_or_else(|| "No output backend is running".to_string())?;
    active.scheduler.handle().submit_frames(frames)
        .map_err(|error| format!("Could not queue effect universe frames: {error:?}"))?;
    Ok(universes)
}



#[tauri::command]
fn validate_project_document(document: ProjectDocument) -> Result<(), String> {
    document.validate().map_err(|error| format!("Project validation failed: {error:?}"))
}

#[tauri::command]
fn load_project_document(path: String) -> Result<ProjectDocument, String> {
    if path.trim().is_empty() {
        return Err("Project path must not be empty".into());
    }
    load_project(Path::new(&path)).map_err(|error| format!("Could not load project: {error:?}"))
}

#[tauri::command]
fn save_project_document(path: String, document: ProjectDocument) -> Result<(), String> {
    if path.trim().is_empty() {
        return Err("Project path must not be empty".into());
    }
    save_project_atomic(Path::new(&path), &document)
        .map_err(|error| format!("Could not save project: {error:?}"))
}

#[tauri::command]
fn import_gdtf_archive(bytes: Vec<u8>, file_name: Option<String>) -> Result<GdtfImportResult, String> {
    if bytes.is_empty() {
        return Err("GDTF archive is empty".into());
    }
    import_gdtf(Cursor::new(bytes), file_name.as_deref())
        .map_err(|error| format!("GDTF import failed: {}", error.0))
}


#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct SerialPortDescriptor {
    port_name: String,
    port_type: String,
}

#[tauri::command]
fn list_serial_ports() -> Result<Vec<SerialPortDescriptor>, String> {
    let ports = serialport::available_ports()
        .map_err(|error| format!("Could not enumerate serial ports: {error}"))?;
    Ok(ports.into_iter().map(|port| {
        let port_type = match port.port_type {
            serialport::SerialPortType::UsbPort(_) => "usb",
            serialport::SerialPortType::PciPort => "pci",
            serialport::SerialPortType::BluetoothPort => "bluetooth",
            serialport::SerialPortType::Unknown => "unknown",
        };
        SerialPortDescriptor { port_name: port.port_name, port_type: port_type.into() }
    }).collect())
}

#[tauri::command]
fn start_enttec_pro_output(
    state: State<'_, AppState>,
    port_name: String,
    universe: u32,
    confirmed_physical_output: bool,
) -> Result<OutputStatus, String> {
    if !confirmed_physical_output {
        return Err("Explicit confirmation is required before starting physical USB-DMX output".into());
    }
    let config = EnttecProConfig { port_name, universe: UniverseId(universe) };
    let driver = EnttecProOutput::new(config)
        .map_err(|error| format!("Invalid ENTTEC DMX USB Pro configuration: {error}"))?;
    install_output(&state, driver, "enttec-dmx-usb-pro")
}

#[tauri::command]
fn get_output_status(state: State<'_, AppState>) -> OutputStatus {
    state.output.lock().ok()
        .and_then(|output| output.as_ref().map(|active| OutputStatus::from_stats(active.scheduler.stats(), active.mode)))
        .unwrap_or_default()
}

#[tauri::command]
fn get_output_monitor_frames(state: State<'_, AppState>) -> Vec<RenderedUniverseFrame> {
    state.output.lock().ok()
        .and_then(|output| output.as_ref().map(|active| active.scheduler.handle().snapshot_frames()))
        .unwrap_or_default()
        .into_iter()
        .map(|(universe, frame)| RenderedUniverseFrame { universe: universe.0, slots: frame.slots().to_vec() })
        .collect()
}

#[tauri::command]
fn stop_output(state: State<'_, AppState>) -> Result<(), String> {
    let active = state.output.lock().map_err(|_| "output state lock is poisoned".to_string())?.take();
    if let Some(active) = active {
        active.scheduler.shutdown().map_err(|error| format!("{error:?}"))?;
    }
    Ok(())
}


#[cfg(test)]
mod tests {
    use super::*;
    use open_dmx_network_interfaces::LocalIpv4Address;


    fn test_interface(is_up: bool, is_loopback: bool, broadcast: Option<Ipv4Addr>) -> LocalNetworkInterface {
        LocalNetworkInterface {
            name: "test0".into(),
            index: Some(1),
            ipv4_addresses: vec![LocalIpv4Address {
                ip: Ipv4Addr::new(192, 168, 1, 10),
                netmask: Ipv4Addr::new(255, 255, 255, 0),
                broadcast,
            }],
            is_loopback,
            is_up,
            is_point_to_point: false,
            mac_address: None,
        }
    }

    #[test]
    fn virtual_replay_rejects_every_non_virtual_backend() {
        assert!(ensure_virtual_replay_backend("virtual").is_ok());
        for backend in ["artnet", "sacn-e1.31", "enttec-dmx-usb-pro", "not-configured"] {
            assert!(ensure_virtual_replay_backend(backend).is_err(), "accepted {}", backend);
        }
    }

    #[test]
    fn resolves_artnet_broadcast_from_selected_interface() {
        let interfaces = vec![test_interface(true, false, Some(Ipv4Addr::new(192, 168, 1, 255)))];
        assert_eq!(
            resolve_artnet_broadcast(Ipv4Addr::new(192, 168, 1, 10), None, &interfaces).unwrap(),
            Ipv4Addr::new(192, 168, 1, 255)
        );
        assert_eq!(
            resolve_artnet_broadcast(
                Ipv4Addr::new(192, 168, 1, 10),
                Some("255.255.255.255"),
                &interfaces,
            ).unwrap(),
            Ipv4Addr::BROADCAST
        );
    }

    #[test]
    fn rejects_inactive_loopback_missing_and_mismatched_broadcast_interfaces() {
        let ip = Ipv4Addr::new(192, 168, 1, 10);
        assert!(resolve_artnet_broadcast(ip, None, &[test_interface(false, false, Some(Ipv4Addr::new(192, 168, 1, 255)))]).is_err());
        assert!(resolve_artnet_broadcast(ip, None, &[test_interface(true, true, Some(Ipv4Addr::new(192, 168, 1, 255)))]).is_err());
        assert!(resolve_artnet_broadcast(ip, None, &[test_interface(true, false, None)]).is_err());
        assert!(resolve_artnet_broadcast(ip, Some("192.168.2.255"), &[test_interface(true, false, Some(Ipv4Addr::new(192, 168, 1, 255)))]).is_err());
    }


    #[test]
    fn artnet_discovery_requires_a_matching_active_interface_and_broadcast() {
        let interface = LocalNetworkInterface {
            name: "eth0".into(),
            index: Some(2),
            ipv4_addresses: vec![LocalIpv4Address {
                ip: Ipv4Addr::new(192, 168, 1, 10),
                netmask: Ipv4Addr::new(255, 255, 255, 0),
                broadcast: Some(Ipv4Addr::new(192, 168, 1, 255)),
            }],
            is_loopback: false,
            is_up: true,
            is_point_to_point: false,
            mac_address: None,
        };
        assert!(validate_artnet_discovery_interface(
            Ipv4Addr::new(192, 168, 1, 10),
            Ipv4Addr::new(192, 168, 1, 255),
            &[interface.clone()],
        ).is_ok());
        assert!(validate_artnet_discovery_interface(
            Ipv4Addr::new(192, 168, 1, 10),
            Ipv4Addr::new(192, 168, 2, 255),
            &[interface.clone()],
        ).is_err());
        assert!(validate_artnet_discovery_interface(
            Ipv4Addr::new(192, 168, 1, 10),
            Ipv4Addr::BROADCAST,
            &[interface],
        ).is_ok());
    }

    #[test]
    fn sacn_cid_is_created_once_and_reused_across_starts() {
        let directory = tempfile::tempdir().unwrap();
        let first = load_or_create_sacn_cid(directory.path()).unwrap();
        let second = load_or_create_sacn_cid(directory.path()).unwrap();
        assert_eq!(first, second);
        assert_eq!(
            fs::read_to_string(directory.path().join("sacn-cid.txt")).unwrap(),
            first.to_string()
        );
    }

    #[test]
    fn invalid_persisted_sacn_cid_is_reported_instead_of_silently_rotated() {
        let directory = tempfile::tempdir().unwrap();
        fs::write(directory.path().join("sacn-cid.txt"), "not-a-uuid").unwrap();
        assert!(load_or_create_sacn_cid(directory.path()).unwrap_err().contains("invalid"));
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![
            get_runtime_status, start_virtual_output, start_artnet_output,
            start_sacn_output, list_network_interfaces, discover_artnet, submit_dmx_frame, submit_virtual_replay_frame, render_fixture_controls, render_and_submit_fixture_controls, render_and_submit_effect_controls,
            validate_project_document, load_project_document, save_project_document, import_gdtf_archive,
            list_serial_ports, start_enttec_pro_output, get_output_status, get_output_monitor_frames, stop_output
        ])
        .run(tauri::generate_context!())
        .expect("error while running Open DMX");
}
