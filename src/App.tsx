import { useCallback, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

type Backend = "virtual" | "artnet" | "sacn";
type RuntimeStatus = {
  application: string; version: string; phase: string;
  coreReady: boolean; outputReady: boolean; outputMode: string; universes: number;
};
type OutputStatus = {
  running: boolean; driverState: string; backend: string; framesReceived: number; framesCoalesced: number;
  framesRejected: number; framesSent: number; sendErrors: number; ticks: number;
  activeUniverses: number; lastError: string | null;
  perUniverse: { universe: number; framesSent: number; sendErrors: number; lastError: string | null }[];
};
type UniverseMapping = { applicationUniverse: number; protocolUniverse: number };

const initialRuntime: RuntimeStatus = {
  application: "Open DMX", version: "0.1.0", phase: "Connecting to native core…",
  coreReady: false, outputReady: false, outputMode: "not-configured", universes: 0,
};
const initialOutput: OutputStatus = {
  running: false, driverState: "stopped", backend: "not-configured", framesReceived: 0, framesCoalesced: 0,
  framesRejected: 0, framesSent: 0, sendErrors: 0, ticks: 0,
  activeUniverses: 0, lastError: null, perUniverse: [],
};

function parseMappings(value: string): UniverseMapping[] {
  const entries = value.split(",").map((entry) => entry.trim()).filter(Boolean);
  if (!entries.length) throw new Error("Enter at least one universe mapping.");
  return entries.map((entry) => {
    const parts = entry.split("=");
    if (parts.length !== 2) throw new Error(`Invalid mapping "${entry}". Use appUniverse=protocolUniverse.`);
    const applicationUniverse = Number(parts[0].trim());
    const protocolUniverse = Number(parts[1].trim());
    if (!Number.isInteger(applicationUniverse) || applicationUniverse < 1) throw new Error(`Invalid application universe in "${entry}". IDs start at 1.`);
    if (!Number.isInteger(protocolUniverse) || protocolUniverse < 0 || protocolUniverse > 65535) throw new Error(`Invalid protocol universe in "${entry}".`);
    return { applicationUniverse, protocolUniverse };
  });
}

function Icon({ name }: { name: string }) {
  const paths: Record<string, string> = {
    overview: "M3 4h18v16H3z M3 9h18 M9 9v11",
    setup: "M4 5h16M4 12h16M4 19h16 M8 2v6 M16 9v6 M8 16v6",
    control: "M4 19V5m0 14h16M8 15l3-4 3 2 5-7",
    show: "M5 4v16l14-8z",
    touch: "M8 11V5a2 2 0 0 1 4 0v5-2a2 2 0 0 1 4 0v3-1a2 2 0 0 1 4 0v5c0 4-2 6-6 6h-2c-2 0-3-1-4-2l-4-4a2 2 0 0 1 3-3l1 1",
  };
  return <svg viewBox="0 0 24 24" aria-hidden="true"><path d={paths[name] ?? paths.overview} /></svg>;
}

export default function App() {
  const [runtime, setRuntime] = useState(initialRuntime);
  const [output, setOutput] = useState(initialOutput);
  const [backend, setBackend] = useState<Backend>("virtual");
  const [artnetTarget, setArtnetTarget] = useState("192.168.1.50:6454");
  const [artnetMappings, setArtnetMappings] = useState("1=0");
  const [sacnSource, setSacnSource] = useState("Open DMX");
  const [sacnMappings, setSacnMappings] = useState("1=1");
  const [sacnPriority, setSacnPriority] = useState("100");
  const [networkArmed, setNetworkArmed] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const refreshStatus = useCallback(async () => {
    const [runtimeStatus, outputStatus] = await Promise.all([
      invoke<RuntimeStatus>("get_runtime_status"),
      invoke<OutputStatus>("get_output_status"),
    ]);
    setRuntime(runtimeStatus);
    setOutput(outputStatus);
    setError(null);
  }, []);

  useEffect(() => {
    let active = true;
    Promise.all([invoke<RuntimeStatus>("get_runtime_status"), invoke<OutputStatus>("get_output_status")])
      .then(([runtimeStatus, outputStatus]) => {
        if (!active) return;
        setRuntime(runtimeStatus);
        setOutput(outputStatus);
      })
      .catch((reason: unknown) => {
        if (!active) return;
        setError(reason instanceof Error ? reason.message : String(reason));
        setRuntime((current) => ({ ...current, phase: "Native core unavailable" }));
      });
    return () => { active = false; };
  }, []);

  // This timer refreshes display-only telemetry. Rust owns every DMX output deadline.
  useEffect(() => {
    if (!output.running) return;
    const timer = window.setInterval(() => {
      refreshStatus().catch((reason: unknown) => setError(reason instanceof Error ? reason.message : String(reason)));
    }, 500);
    return () => window.clearInterval(timer);
  }, [output.running, refreshStatus]);

  async function runCommand(action: () => Promise<unknown>) {
    setBusy(true);
    setError(null);
    try { await action(); await refreshStatus(); }
    catch (reason) { setError(reason instanceof Error ? reason.message : String(reason)); }
    finally { setBusy(false); }
  }

  function startSelectedOutput() {
    return runCommand(async () => {
      if (backend === "virtual") { await invoke("start_virtual_output"); return; }
      if (!networkArmed) throw new Error("Confirm the network-output warning before starting.");
      if (backend === "artnet") {
        await invoke("start_artnet_output", { target: artnetTarget, mappings: parseMappings(artnetMappings), useSequence: true, confirmedNetworkOutput: networkArmed });
        return;
      }
      const priority = Number(sacnPriority);
      if (!Number.isInteger(priority) || priority < 0 || priority > 200) throw new Error("sACN priority must be an integer from 0 to 200.");
      await invoke("start_sacn_output", { sourceName: sacnSource, mappings: parseMappings(sacnMappings), priority, previewData: false, confirmedNetworkOutput: networkArmed });
    });
  }

  const stopOutput = () => runCommand(async () => { await invoke("stop_output"); setNetworkArmed(false); });
  function sendTestFrame() {
    return runCommand(async () => {
      const universe = backend === "artnet"
        ? parseMappings(artnetMappings)[0].applicationUniverse
        : backend === "sacn"
          ? parseMappings(sacnMappings)[0].applicationUniverse
          : 1;
      const slots = Array.from({ length: 512 }, () => 0);
      slots[0] = 255; slots[1] = 128; slots[2] = 64;
      await invoke("submit_dmx_frame", { universe, slots });
    });
  }

  const outputIsVirtual = output.backend === "virtual" || output.backend === "virtual-test";
  const outputFaulted = output.driverState === "faulted";
  const coreLabel = runtime.coreReady ? "CORE READY" : "CORE STARTING";

  return (
    <div className="app-shell">
      <header className="app-toolbar">
        <div className="brand">
          <div className="brand-symbol">OD</div>
          <div className="brand-name">OPEN DMX <span>LIGHTING CONTROL</span></div>
        </div>
        <div className="toolbar-divider" />
        <div className="project-name"><span>PROJECT</span><strong>No project open</strong></div>
        <div className="toolbar-spacer" />
        <div className="toolbar-status"><i className={runtime.coreReady ? "lamp ready" : "lamp"} />{coreLabel}</div>
        <div className="toolbar-status"><i className={outputFaulted ? "lamp fault" : output.running ? "lamp ready" : "lamp"} />{outputFaulted ? "OUTPUT FAULT" : output.running ? `OUTPUT ON · ${output.backend.toUpperCase()}` : "OUTPUT OFF"}</div>
        <div className="toolbar-version">v{runtime.version}</div>
      </header>

      <div className="app-body">
        <nav className="workspace-nav" aria-label="Workspaces">
          <div className="nav-caption">WORKSPACES</div>
          <button className="nav-entry active" type="button" aria-current="page"><Icon name="overview" /><span>Overview</span></button>
          <button className="nav-entry" type="button" disabled title="Setup is not implemented yet"><Icon name="setup" /><span>Setup</span></button>
          <button className="nav-entry" type="button" disabled title="Control is not implemented yet"><Icon name="control" /><span>Control</span></button>
          <button className="nav-entry" type="button" disabled title="Show Builder is not implemented yet"><Icon name="show" /><span>Show Builder</span></button>
          <button className="nav-entry" type="button" disabled title="Touch is not implemented yet"><Icon name="touch" /><span>Touch</span></button>
          <div className="nav-bottom">
            <div className="nav-caption">SESSION</div>
            <div className="session-state"><i className={error ? "lamp fault" : "lamp ready"} />{error ? "Needs attention" : "Local computer"}</div>
            <span className="build-label">DEVELOPMENT BUILD</span>
          </div>
        </nav>

        <main className="work-area">
          <div className="page-toolbar">
            <div className="page-title"><span>OPEN DMX</span><b>/</b><strong>OVERVIEW</strong></div>
            <div className="page-actions"><span className="connection-copy">{runtime.phase}</span><button className="small-button" type="button" onClick={() => runCommand(refreshStatus)} disabled={busy}>Refresh status</button></div>
          </div>

          <div className="console-layout">
            <section className="main-console">
              <div className="section-heading">
                <div><span className="section-label">OUTPUT SYSTEM</span><h1>DMX output</h1></div>
                <div className={outputFaulted ? "running-label is-faulted" : output.running ? "running-label is-running" : "running-label"}><i />{outputFaulted ? "FAULTED" : output.running ? "RUNNING" : "STOPPED"}</div>
              </div>

              <div className="output-selector">
                <span className="form-caption">OUTPUT DRIVER</span>
                <div className="driver-options" role="group" aria-label="Output driver">
                  <button type="button" className={backend === "virtual" ? "driver-option selected" : "driver-option"} disabled={busy || output.running} onClick={() => { setBackend("virtual"); setNetworkArmed(false); }}>Virtual</button>
                  <button type="button" className={backend === "artnet" ? "driver-option selected" : "driver-option"} disabled={busy || output.running} onClick={() => { setBackend("artnet"); setNetworkArmed(false); }}>Art-Net</button>
                  <button type="button" className={backend === "sacn" ? "driver-option selected" : "driver-option"} disabled={busy || output.running} onClick={() => { setBackend("sacn"); setNetworkArmed(false); }}>sACN</button>
                </div>
              </div>

              <div className="configuration">
                <div className="configuration-heading"><span>CONFIGURATION</span><span>{backend === "virtual" ? "NO NETWORK TRANSMISSION" : backend === "artnet" ? "ART-NET · UDP 6454" : "E1.31 · sACN"}</span></div>
                {backend === "virtual" && <div className="info-row"><span className="info-mark">i</span><p>Virtual output keeps submitted DMX frames in memory. It does not transmit to physical fixtures.</p></div>}
                {backend === "artnet" && <>
                  <label className="form-row"><span>Target address</span><input value={artnetTarget} disabled={busy || output.running} onChange={(event) => setArtnetTarget(event.target.value)} placeholder="192.168.1.50:6454" /></label>
                  <label className="form-row"><span>Universe mapping</span><input value={artnetMappings} disabled={busy || output.running} onChange={(event) => setArtnetMappings(event.target.value)} placeholder="1=0, 2=1, 3=2" /></label>
                  <div className="mapping-hint">Application universe = Art-Net Port-Address. Example: 1=0 maps application universe 1 to Port-Address 0.</div>
                  <div className="warning-row"><strong>NETWORK OUTPUT</strong><span>ArtDmx data will be sent by unicast to the configured target. Discovery and subscription checks are not implemented.</span></div>
                  <label className="confirm-row"><input type="checkbox" checked={networkArmed} disabled={busy || output.running} onChange={(event) => setNetworkArmed(event.target.checked)} /><span>I have checked the target and universe mapping.</span></label>
                </>}
                {backend === "sacn" && <>
                  <label className="form-row"><span>Source name</span><input value={sacnSource} disabled={busy || output.running} onChange={(event) => setSacnSource(event.target.value)} /></label>
                  <label className="form-row"><span>Universe mapping</span><input value={sacnMappings} disabled={busy || output.running} onChange={(event) => setSacnMappings(event.target.value)} placeholder="1=1, 2=2, 3=3" /></label>
                  <label className="form-row"><span>Priority</span><input type="number" min="0" max="200" value={sacnPriority} disabled={busy || output.running} onChange={(event) => setSacnPriority(event.target.value)} /></label>
                  <div className="mapping-hint">Application universe = E1.31 universe (1–63999).</div>
                  <div className="warning-row"><strong>NETWORK OUTPUT</strong><span>sACN packets will be transmitted using the configured source identity.</span></div>
                  <label className="confirm-row"><input type="checkbox" checked={networkArmed} disabled={busy || output.running} onChange={(event) => setNetworkArmed(event.target.checked)} /><span>I have checked the source and universe mapping.</span></label>
                </>}
              </div>

              <div className="output-controls">
                <button className="action-button start" type="button" onClick={startSelectedOutput} disabled={busy || output.running || (backend !== "virtual" && !networkArmed)}>{busy ? "PLEASE WAIT…" : "START OUTPUT"}</button>
                <button className="action-button" type="button" onClick={sendTestFrame} disabled={busy || !output.running}>SEND TEST FRAME · U1</button>
                <button className="action-button stop" type="button" onClick={stopOutput} disabled={busy || !output.running}>STOP OUTPUT</button>
              </div>
              {error && <div className="error-message"><strong>Application error</strong><span>{error}</span></div>}
              {output.lastError && <div className="error-message"><strong>Output warning</strong><span>{output.lastError}</span></div>}
            </section>

            <aside className="monitor-panel">
              <div className="monitor-heading"><span className="section-label">ENGINE MONITOR</span><h2>Live status</h2></div>
              <div className="monitor-state"><span>Output state</span><strong className={outputFaulted ? "state-error" : output.running ? "state-on" : ""}>{outputFaulted ? "Faulted" : output.running ? "Active" : "Stopped"}</strong></div>
              <div className="monitor-state"><span>Driver</span><strong>{output.running ? output.backend : "—"}</strong></div>
              <div className="monitor-state"><span>Active universes</span><strong>{output.activeUniverses}</strong></div>
              <div className="monitor-state"><span>Scheduler ticks</span><strong>{output.ticks.toLocaleString()}</strong></div>
              <div className="monitor-state"><span>Frames submitted</span><strong>{output.framesSent.toLocaleString()}</strong></div>
              <div className="monitor-state"><span>Frames received</span><strong>{output.framesReceived.toLocaleString()}</strong></div>
              <div className="monitor-state"><span>Coalesced</span><strong>{output.framesCoalesced.toLocaleString()}</strong></div>
              <div className="monitor-state"><span>Rejected</span><strong>{output.framesRejected.toLocaleString()}</strong></div>
              <div className="monitor-state"><span>Send errors</span><strong className={output.sendErrors ? "state-error" : ""}>{output.sendErrors.toLocaleString()}</strong></div>
              <div className="monitor-footnote">Counters describe scheduler/driver submissions, not independently verified light output.</div>
            </aside>
          </div>

          <section className="universe-section">
            <div className="table-heading"><div><span className="section-label">OUTPUT DIAGNOSTICS</span><h2>Universe activity</h2></div><span>{output.perUniverse.length} ACTIVE ENTRIES</span></div>
            {output.perUniverse.length ? <table><thead><tr><th>UNIVERSE</th><th>SUCCESSFUL SUBMISSIONS</th><th>ERRORS</th><th>LAST ERROR</th></tr></thead><tbody>{output.perUniverse.map((item) => <tr key={item.universe}><td>U{item.universe}</td><td>{item.framesSent.toLocaleString()}</td><td className={item.sendErrors ? "state-error" : ""}>{item.sendErrors}</td><td className="last-error">{item.lastError ?? "—"}</td></tr>)}</tbody></table> : <div className="empty-table">No active universe output. Start an output driver to see activity here.</div>}
          </section>

          <footer className="status-bar"><span><i className={runtime.coreReady ? "lamp ready" : "lamp"} />{runtime.coreReady ? "NATIVE CORE CONNECTED" : "NATIVE CORE NOT READY"}</span><span>{output.running ? `OUTPUT ACTIVE · ${output.backend.toUpperCase()}` : "OUTPUT INACTIVE"}</span><span>{outputIsVirtual && output.running ? "VIRTUAL SESSION" : output.running ? "NETWORK / DEVICE SESSION" : "READY"}</span></footer>
        </main>
      </div>
    </div>
  );
}
