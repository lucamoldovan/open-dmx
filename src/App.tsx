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
    if (!Number.isInteger(applicationUniverse) || applicationUniverse < 1) {
      throw new Error(`Invalid application universe in "${entry}". IDs start at 1.`);
    }
    if (!Number.isInteger(protocolUniverse) || protocolUniverse < 0 || protocolUniverse > 65535) {
      throw new Error(`Invalid protocol universe in "${entry}".`);
    }
    return { applicationUniverse, protocolUniverse };
  });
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
    Promise.all([
      invoke<RuntimeStatus>("get_runtime_status"),
      invoke<OutputStatus>("get_output_status"),
    ]).then(([runtimeStatus, outputStatus]) => {
      if (!active) return;
      setRuntime(runtimeStatus);
      setOutput(outputStatus);
    }).catch((reason: unknown) => {
      if (!active) return;
      setError(reason instanceof Error ? reason.message : String(reason));
      setRuntime((current) => ({ ...current, phase: "Native core unavailable" }));
    });
    return () => { active = false; };
  }, []);

  // Display-only telemetry polling. DMX cadence and output remain Rust-owned.
  useEffect(() => {
    if (!output.running) return;
    const timer = window.setInterval(() => {
      refreshStatus().catch((reason: unknown) => {
        setError(reason instanceof Error ? reason.message : String(reason));
      });
    }, 500);
    return () => window.clearInterval(timer);
  }, [output.running, refreshStatus]);

  async function runCommand(action: () => Promise<unknown>) {
    setBusy(true);
    setError(null);
    try {
      await action();
      await refreshStatus();
    } catch (reason) {
      setError(reason instanceof Error ? reason.message : String(reason));
    } finally {
      setBusy(false);
    }
  }

  function startSelectedOutput() {
    return runCommand(async () => {
      if (backend === "virtual") {
        await invoke("start_virtual_output");
        return;
      }
      if (!networkArmed) throw new Error("Confirm the network-output warning before starting.");
      if (backend === "artnet") {
        await invoke("start_artnet_output", {
          target: artnetTarget,
          mappings: parseMappings(artnetMappings),
          useSequence: true,
          confirmedNetworkOutput: networkArmed,
        });
        return;
      }
      const priority = Number(sacnPriority);
      if (!Number.isInteger(priority) || priority < 0 || priority > 200) {
        throw new Error("sACN priority must be an integer from 0 to 200.");
      }
      await invoke("start_sacn_output", {
        sourceName: sacnSource,
        mappings: parseMappings(sacnMappings),
        priority,
        previewData: false,
        confirmedNetworkOutput: networkArmed,
      });
    });
  }

  const stopOutput = () => runCommand(async () => {
    await invoke("stop_output");
    setNetworkArmed(false);
  });

  function sendTestFrame() {
    const slots = Array.from({ length: 512 }, () => 0);
    slots[0] = 255;
    slots[1] = 128;
    slots[2] = 64;
    return runCommand(() => invoke("submit_dmx_frame", { universe: 1, slots }));
  }

  return (
    <main className="app-shell">
      <header className="topbar">
        <div className="brand">
          <div className="brand-mark">OD</div>
          <div><div className="brand-name">OPEN DMX</div><div className="brand-caption">LIGHTING CONTROL</div></div>
        </div>
        <div className="topbar-right">
          <span className={runtime.outputReady ? "connection-dot active" : "connection-dot"} />
          <span>LOCAL SESSION</span><span className="version">v{runtime.version}</span>
        </div>
      </header>

      <nav className="workspace-nav" aria-label="Workspaces">
        <button className="nav-item active" type="button">Overview</button>
        <button className="nav-item" type="button" disabled>Setup</button>
        <button className="nav-item" type="button" disabled>Control</button>
        <button className="nav-item" type="button" disabled>Touch</button>
        <span className="nav-note">WORKSPACES WILL BE ENABLED AS THEY ARE IMPLEMENTED</span>
      </nav>

      <section className="content">
        <div className="eyebrow">DEVELOPMENT BUILD / OUTPUT FOUNDATION</div>
        <div className="heading-row">
          <div>
            <h1>Lighting control, built on a reliable core.</h1>
            <p className="subtitle">A native Rust scheduler with virtual, Art-Net and sACN output backends.</p>
          </div>
          <span className="status-pill"><span className="status-dot" />{output.running ? "OUTPUT ACTIVE" : "FOUNDATION"}</span>
        </div>

        <section className="status-grid" aria-label="Application status">
          <article className="status-card">
            <div className="card-label">NATIVE CORE</div><div className="card-value">{error ? "Attention" : "Connected"}</div>
            <div className="card-detail">{runtime.phase}</div>
          </article>
          <article className="status-card">
            <div className="card-label">OUTPUT ENGINE</div><div className="card-value">{output.running ? "Running" : "Stopped"}</div>
            <div className="card-detail">{output.running ? output.backend : "No output backend is currently active."}</div>
          </article>
          <article className="status-card">
            <div className="card-label">ACTIVE UNIVERSES</div><div className="card-value">{output.activeUniverses}</div>
            <div className="card-detail">Scheduler resource cap: 64 universes in this development profile.</div>
          </article>
        </section>

        <section className="work-panel output-panel">
          <div className="panel-heading">
            <div><div className="card-label">OUTPUT / DIAGNOSTICS</div><h2>Output engine</h2></div>
            <span className={output.running ? "engine-state running" : "engine-state"}>{output.running ? "RUNNING" : "STOPPED"}</span>
          </div>

          <div className="backend-config">
            <label className="field">
              <span>OUTPUT BACKEND</span>
              <select value={backend} disabled={busy || output.running} onChange={(event) => { setBackend(event.target.value as Backend); setNetworkArmed(false); }}>
                <option value="virtual">Virtual test output</option>
                <option value="artnet">Art-Net 4 · unicast</option>
                <option value="sacn">sACN · E1.31</option>
              </select>
            </label>

            {backend === "artnet" && (
              <div className="config-grid">
                <label className="field">
                  <span>NODE TARGET · IP:PORT</span>
                  <input value={artnetTarget} disabled={busy || output.running} onChange={(event) => setArtnetTarget(event.target.value)} placeholder="192.168.1.50:6454" />
                </label>
                <label className="field">
                  <span>UNIVERSE MAP · APP=ART-NET PORT-ADDRESS</span>
                  <input value={artnetMappings} disabled={busy || output.running} onChange={(event) => setArtnetMappings(event.target.value)} placeholder="1=0, 2=1, 3=2" />
                </label>
              </div>
            )}

            {backend === "sacn" && (
              <div className="config-grid">
                <label className="field">
                  <span>SOURCE NAME</span>
                  <input value={sacnSource} disabled={busy || output.running} onChange={(event) => setSacnSource(event.target.value)} />
                </label>
                <label className="field">
                  <span>UNIVERSE MAP · APP=E1.31 UNIVERSE</span>
                  <input value={sacnMappings} disabled={busy || output.running} onChange={(event) => setSacnMappings(event.target.value)} placeholder="1=1, 2=2, 3=3" />
                </label>
                <label className="field">
                  <span>sACN PRIORITY · 0–200</span>
                  <input type="number" min="0" max="200" value={sacnPriority} disabled={busy || output.running} onChange={(event) => setSacnPriority(event.target.value)} />
                </label>
              </div>
            )}

            {backend !== "virtual" && (
              <>
                <div className="network-warning">
                  {backend === "artnet"
                    ? "This sends live ArtDmx packets by unicast to the configured target on UDP 6454. Node discovery and subscription checks are not implemented yet."
                    : "This starts an sACN source using the library's default IPv4 multicast behavior. Confirm the network/interface before enabling it."}
                </div>
                <label className="arm-check">
                  <input type="checkbox" checked={networkArmed} disabled={busy || output.running} onChange={(event) => setNetworkArmed(event.target.checked)} />
                  <span>I understand that starting this backend transmits live DMX data on the network.</span>
                </label>
              </>
            )}
          </div>

          <p className="panel-description">
            Virtual mode stores frames in memory only. Network modes transmit real packets; configure the destination and universe mapping carefully.
          </p>
          <div className="control-actions">
            <button type="button" className="action-button primary" onClick={startSelectedOutput} disabled={busy || output.running || (backend !== "virtual" && !networkArmed)}>
              {busy ? "Working…" : "Start configured output"}
            </button>
            <button type="button" className="action-button" onClick={sendTestFrame} disabled={busy || !output.running}>Send test frame · App U1</button>
            <button type="button" className="action-button danger" onClick={stopOutput} disabled={busy || !output.running}>Stop output</button>
          </div>

          <div className="telemetry-grid">
            <div className="telemetry-item"><span>FRAMES SENT</span><strong>{output.framesSent.toLocaleString()}</strong></div>
            <div className="telemetry-item"><span>FRAMES RECEIVED</span><strong>{output.framesReceived.toLocaleString()}</strong></div>
            <div className="telemetry-item"><span>COALESCED</span><strong>{output.framesCoalesced.toLocaleString()}</strong></div>
            <div className="telemetry-item"><span>OUTPUT ERRORS</span><strong>{output.sendErrors.toLocaleString()}</strong></div>
            <div className="telemetry-item"><span>SCHEDULER TICKS</span><strong>{output.ticks.toLocaleString()}</strong></div>
            <div className="telemetry-item"><span>OUTPUT MODE</span><strong className="mode-value">{output.backend}</strong></div>
          </div>
          {output.perUniverse.length > 0 && (
            <div className="universe-health">
              <div className="card-label">PER-UNIVERSE OUTPUT HEALTH</div>
              {output.perUniverse.map((item) => (
                <div className="universe-row" key={item.universe}>
                  <strong>APP U{item.universe}</strong>
                  <span>{item.framesSent.toLocaleString()} frames sent</span>
                  <span className={item.sendErrors > 0 ? "universe-errors has-errors" : "universe-errors"}>{item.sendErrors} errors</span>
                  {item.lastError && <span className="universe-error-detail">{item.lastError}</span>}
                </div>
              ))}
            </div>
          )}
          {output.lastError && <div className="inline-warning">Output warning: {output.lastError}</div>}
          {error && <div className="inline-warning">Application error: {error}</div>}
        </section>

        <section className="work-panel">
          <div className="panel-heading">
            <div><div className="card-label">PROJECT STATUS</div><h2>Foundation milestone</h2></div>
            <span className="milestone-tag">M0 / IN PROGRESS</span>
          </div>
          <div className="milestone-list">
            <div className="milestone-row done"><span className="check">✓</span><span>React + TypeScript application shell</span><span className="row-state">SCAFFOLDED</span></div>
            <div className="milestone-row done"><span className="check">✓</span><span>Tauri native output commands</span><span className="row-state">CONNECTED</span></div>
            <div className="milestone-row done"><span className="check">✓</span><span>Virtual / Art-Net / sACN driver adapters</span><span className="row-state">PROTOTYPED</span></div>
            <div className="milestone-row"><span className="pending-mark">○</span><span>Art-Net discovery and network interoperability</span><span className="row-state">IN PROGRESS</span></div>
            <div className="milestone-row"><span className="pending-mark">○</span><span>Fixture Setup and Control workspaces</span><span className="row-state">PLANNED</span></div>
          </div>
        </section>

        <footer className="footer-note">
          <span>{output.running && output.backend !== "virtual-test" ? "LIVE NETWORK OUTPUT ENABLED" : "VIRTUAL OUTPUT DOES NOT SEND PHYSICAL DMX"}</span>
          <span>Native bridge: {runtime.outputMode}</span>
        </footer>
      </section>
    </main>
  );
}
