import { useCallback, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

type Backend = "virtual" | "artnet" | "sacn";
type RuntimeStatus = {
  application: string; version: string; phase: string;
  outputReady: boolean; outputMode: string; universes: number;
};
type OutputStatus = {
  running: boolean; backend: string; framesReceived: number; framesCoalesced: number;
  framesRejected: number; framesSent: number; sendErrors: number; ticks: number;
  activeUniverses: number; lastError: string | null;
  perUniverse: { universe: number; framesSent: number; sendErrors: number; lastError: string | null }[];
};
type UniverseMapping = { applicationUniverse: number; protocolUniverse: number };

const initialRuntime: RuntimeStatus = {
  application: "Open DMX", version: "0.1.0", phase: "Connecting to native core…",
  outputReady: false, outputMode: "not-configured", universes: 0,
};
const initialOutput: OutputStatus = {
  running: false, backend: "not-configured", framesReceived: 0, framesCoalesced: 0,
  framesRejected: 0, framesSent: 0, sendErrors: 0, ticks: 0,
  activeUniverses: 0, lastError: null, perUniverse: [],
};

function parseMappings(value: string): UniverseMapping[] {
  const entries = value.split(",").map((entry) => entry.trim()).filter(Boolean);
  if (entries.length === 0) throw new Error("Enter at least one universe mapping.");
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
    overview: "M3 3h7v7H3z M14 3h7v7h-7z M14 14h7v7h-7z M3 14h7v7H3z",
    setup: "M4 5h16M4 12h16M4 19h16 M8 2v6 M16 9v6 M8 16v6",
    control: "M4 19V5m0 14h16M8 15l3-4 3 2 5-7",
    show: "M5 4v16l14-8z",
    touch: "M8 11V5a2 2 0 0 1 4 0v5-2a2 2 0 0 1 4 0v3-1a2 2 0 0 1 4 0v5c0 4-2 6-6 6h-2c-2 0-3-1-4-2l-4-4a2 2 0 0 1 3-3l1 1",
    output: "M4 7h16M4 12h16M4 17h16 M8 4v6 M16 9v6",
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
    const slots = Array.from({ length: 512 }, () => 0);
    slots[0] = 255; slots[1] = 128; slots[2] = 64;
    return runCommand(() => invoke("submit_dmx_frame", { universe: 1, slots }));
  }

  return (
    <div className="app-shell">
      <header className="topbar">
        <div className="brand-lockup">
          <div className="brand-mark">OD</div>
          <div className="brand-copy"><strong>OPEN DMX</strong><span>LIGHTING CONTROL</span></div>
        </div>
        <div className="project-context"><span className="context-label">PROJECT</span><strong>Untitled Show</strong><span className="unsaved-dot" title="Development project state" /></div>
        <div className="topbar-right">
          <div className="global-status"><span className={runtime.outputReady ? "status-led live" : "status-led"} />{runtime.outputReady ? "CORE READY" : "CORE CONNECTING"}</div>
          <div className={output.running ? "output-indicator active" : "output-indicator"}><span />{output.running ? `OUTPUT · ${output.backend.toUpperCase()}` : "OUTPUT STOPPED"}</div>
          <span className="version">v{runtime.version}</span>
        </div>
      </header>

      <div className="application-body">
        <aside className="sidebar" aria-label="Main workspaces">
          <div className="sidebar-group">
            <span className="sidebar-heading">WORKSPACE</span>
            <button className="side-item selected" type="button" aria-current="page"><Icon name="overview" /><span>Overview</span></button>
            <button className="side-item unavailable" type="button" disabled title="Setup workspace is not implemented yet"><Icon name="setup" /><span>Setup</span><i>SOON</i></button>
            <button className="side-item unavailable" type="button" disabled title="Control workspace is not implemented yet"><Icon name="control" /><span>Control</span><i>SOON</i></button>
            <button className="side-item unavailable" type="button" disabled title="Show Builder is not implemented yet"><Icon name="show" /><span>Show Builder</span><i>SOON</i></button>
            <button className="side-item unavailable" type="button" disabled title="Touch workspace is not implemented yet"><Icon name="touch" /><span>Touch</span><i>SOON</i></button>
          </div>
          <div className="sidebar-bottom">
            <span className="sidebar-heading">SYSTEM</span>
            <div className="side-system"><span className={error ? "system-led error" : "system-led"} />{error ? "Attention required" : "Local session"}</div>
            <span className="sidebar-build">DEVELOPMENT BUILD</span>
          </div>
        </aside>

        <main className="main-workspace">
          <div className="workspace-heading">
            <div><div className="eyebrow">OPEN DMX / WORKSPACE</div><h1>Overview</h1><p>Project health, output routing and system diagnostics.</p></div>
            <div className="heading-meta"><span className="live-clock-dot" />LOCAL SESSION<span className="meta-divider" />{runtime.phase}</div>
          </div>

          <section className="overview-strip" aria-label="System summary">
            <div className="summary-cell"><span>NATIVE CORE</span><strong className={error ? "text-warning" : "text-good"}>{error ? "Attention" : "Connected"}</strong><small>{runtime.phase}</small></div>
            <div className="summary-cell"><span>OUTPUT ENGINE</span><strong>{output.running ? "Running" : "Stopped"}</strong><small>{output.running ? output.backend : "No active output backend"}</small></div>
            <div className="summary-cell"><span>ACTIVE UNIVERSES</span><strong>{output.activeUniverses}<em> / 64</em></strong><small>Current scheduler resource cap</small></div>
            <div className="summary-cell"><span>OUTPUT ERRORS</span><strong className={output.sendErrors > 0 ? "text-warning" : ""}>{output.sendErrors.toLocaleString()}</strong><small>Since current output session</small></div>
          </section>

          <section className="panel output-panel">
            <div className="panel-header">
              <div><div className="section-kicker">OUTPUT / ROUTING</div><h2>Output engine</h2><p>Configure a backend and inspect its live delivery health.</p></div>
              <span className={output.running ? "state-chip running" : "state-chip"}><span />{output.running ? "RUNNING" : "STOPPED"}</span>
            </div>

            <div className="backend-config">
              <label className="field backend-field"><span>OUTPUT BACKEND</span><select value={backend} disabled={busy || output.running} onChange={(event) => { setBackend(event.target.value as Backend); setNetworkArmed(false); }}>
                <option value="virtual">Virtual test output</option><option value="artnet">Art-Net 4 · unicast</option><option value="sacn">sACN · E1.31</option>
              </select></label>
              {backend === "artnet" && <div className="config-grid">
                <label className="field"><span>NODE TARGET · IP:PORT</span><input value={artnetTarget} disabled={busy || output.running} onChange={(event) => setArtnetTarget(event.target.value)} placeholder="192.168.1.50:6454" /></label>
                <label className="field"><span>UNIVERSE MAP · APP=PORT-ADDRESS</span><input value={artnetMappings} disabled={busy || output.running} onChange={(event) => setArtnetMappings(event.target.value)} placeholder="1=0, 2=1, 3=2" /></label>
              </div>}
              {backend === "sacn" && <div className="config-grid">
                <label className="field"><span>SOURCE NAME</span><input value={sacnSource} disabled={busy || output.running} onChange={(event) => setSacnSource(event.target.value)} /></label>
                <label className="field"><span>UNIVERSE MAP · APP=E1.31</span><input value={sacnMappings} disabled={busy || output.running} onChange={(event) => setSacnMappings(event.target.value)} placeholder="1=1, 2=2, 3=3" /></label>
                <label className="field"><span>sACN PRIORITY · 0–200</span><input type="number" min="0" max="200" value={sacnPriority} disabled={busy || output.running} onChange={(event) => setSacnPriority(event.target.value)} /></label>
              </div>}
              {backend !== "virtual" && <>
                <div className="network-warning">{backend === "artnet" ? "ArtDmx packets are sent by unicast to the configured target on UDP 6454. Node discovery and subscription checks are not implemented yet." : "This starts an sACN source using the configured source identity. Confirm the network/interface before enabling it."}</div>
                <label className="arm-check"><input type="checkbox" checked={networkArmed} disabled={busy || output.running} onChange={(event) => setNetworkArmed(event.target.checked)} /><span>I understand that starting this backend transmits live DMX data on the network.</span></label>
              </>}
            </div>

            <div className="panel-actions-row">
              <p className="panel-description">Virtual mode stores frames in memory only. Network modes transmit real packets; verify the destination and universe mapping before starting.</p>
              <div className="control-actions">
                <button type="button" className="button primary" onClick={startSelectedOutput} disabled={busy || output.running || (backend !== "virtual" && !networkArmed)}>{busy ? "Working…" : "Start output"}</button>
                <button type="button" className="button" onClick={sendTestFrame} disabled={busy || !output.running}>Send test frame · U1</button>
                <button type="button" className="button danger" onClick={stopOutput} disabled={busy || !output.running}>Stop output</button>
              </div>
            </div>

            <div className="telemetry-grid">
              <div className="telemetry-item"><span>FRAMES SENT</span><strong>{output.framesSent.toLocaleString()}</strong></div>
              <div className="telemetry-item"><span>FRAMES RECEIVED</span><strong>{output.framesReceived.toLocaleString()}</strong></div>
              <div className="telemetry-item"><span>COALESCED</span><strong>{output.framesCoalesced.toLocaleString()}</strong></div>
              <div className="telemetry-item"><span>REJECTED</span><strong>{output.framesRejected.toLocaleString()}</strong></div>
              <div className="telemetry-item"><span>SCHEDULER TICKS</span><strong>{output.ticks.toLocaleString()}</strong></div>
              <div className="telemetry-item"><span>OUTPUT MODE</span><strong className="mode-value">{output.backend}</strong></div>
            </div>
            {output.perUniverse.length > 0 && <div className="universe-health">
              <div className="section-kicker">PER-UNIVERSE OUTPUT HEALTH</div>
              <div className="universe-table-head"><span>UNIVERSE</span><span>SUCCESSFUL SUBMISSIONS</span><span>ERRORS</span></div>
              {output.perUniverse.map((item) => <div className="universe-row" key={item.universe}>
                <strong>APP U{item.universe}</strong><span>{item.framesSent.toLocaleString()}</span><span className={item.sendErrors > 0 ? "universe-errors has-errors" : "universe-errors"}>{item.sendErrors}</span>
                {item.lastError && <span className="universe-error-detail">{item.lastError}</span>}
              </div>)}
            </div>}
            {output.lastError && <div className="inline-warning">Output warning: {output.lastError}</div>}
            {error && <div className="inline-warning">Application error: {error}</div>}
          </section>

          <footer className="workspace-footer"><span>OPEN DMX · NATIVE LIGHTING ENGINE</span><span>{output.running && output.backend !== "virtual-test" ? "LIVE NETWORK OUTPUT ENABLED" : "VIRTUAL OUTPUT DOES NOT SEND PHYSICAL DMX"}</span><span>v{runtime.version}</span></footer>
        </main>
      </div>
    </div>
  );
}
