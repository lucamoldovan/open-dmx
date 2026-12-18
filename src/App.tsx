import { useCallback, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

type RuntimeStatus = {
  application: string; version: string; phase: string;
  outputReady: boolean; outputMode: string; universes: number;
};
type OutputStatus = {
  running: boolean; framesReceived: number; framesCoalesced: number;
  framesRejected: number; framesSent: number; sendErrors: number;
  ticks: number; activeUniverses: number; lastError: string | null;
};

const initialRuntime: RuntimeStatus = {
  application: "Open DMX", version: "0.1.0", phase: "Connecting to native core…",
  outputReady: false, outputMode: "not-configured", universes: 0,
};
const initialOutput: OutputStatus = {
  running: false, framesReceived: 0, framesCoalesced: 0, framesRejected: 0,
  framesSent: 0, sendErrors: 0, ticks: 0, activeUniverses: 0, lastError: null,
};

export default function App() {
  const [runtime, setRuntime] = useState(initialRuntime);
  const [output, setOutput] = useState(initialOutput);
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

  const startVirtualOutput = () => runCommand(() => invoke("start_virtual_output"));
  const stopOutput = () => runCommand(() => invoke("stop_output"));
  const sendTestFrame = () => {
    const slots = Array.from({ length: 512 }, () => 0);
    slots[0] = 255;
    slots[1] = 128;
    slots[2] = 64;
    return runCommand(() => invoke("submit_virtual_dmx", { universe: 1, slots }));
  };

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
            <p className="subtitle">The native Rust output scheduler is now connected to the desktop application.</p>
          </div>
          <span className="status-pill"><span className="status-dot" />{output.running ? "VIRTUAL ENGINE ACTIVE" : "FOUNDATION"}</span>
        </div>

        <section className="status-grid" aria-label="Application status">
          <article className="status-card">
            <div className="card-label">NATIVE CORE</div><div className="card-value">{error ? "Attention" : "Connected"}</div>
            <div className="card-detail">{runtime.phase}</div>
          </article>
          <article className="status-card">
            <div className="card-label">OUTPUT ENGINE</div><div className="card-value">{output.running ? "Running" : "Stopped"}</div>
            <div className="card-detail">{output.running ? "Virtual test backend — no hardware output." : "No output backend is currently active."}</div>
          </article>
          <article className="status-card">
            <div className="card-label">ACTIVE UNIVERSES</div><div className="card-value">{output.activeUniverses}</div>
            <div className="card-detail">Configured capacity: 64 in this development profile.</div>
          </article>
        </section>

        <section className="work-panel output-panel">
          <div className="panel-heading">
            <div><div className="card-label">OUTPUT / DIAGNOSTICS</div><h2>Virtual DMX engine</h2></div>
            <span className={output.running ? "engine-state running" : "engine-state"}>{output.running ? "RUNNING" : "STOPPED"}</span>
          </div>
          <p className="panel-description">
            Exercise the real Rust scheduler safely. This backend stores DMX frames in memory and does not transmit Art-Net, sACN or USB data.
          </p>
          <div className="control-actions">
            <button type="button" className="action-button primary" onClick={startVirtualOutput} disabled={busy || output.running}>Start virtual output</button>
            <button type="button" className="action-button" onClick={sendTestFrame} disabled={busy || !output.running}>Send test frame · Universe 1</button>
            <button type="button" className="action-button danger" onClick={stopOutput} disabled={busy || !output.running}>Stop output</button>
          </div>
          <div className="telemetry-grid">
            <div className="telemetry-item"><span>FRAMES SENT</span><strong>{output.framesSent.toLocaleString()}</strong></div>
            <div className="telemetry-item"><span>FRAMES RECEIVED</span><strong>{output.framesReceived.toLocaleString()}</strong></div>
            <div className="telemetry-item"><span>COALESCED</span><strong>{output.framesCoalesced.toLocaleString()}</strong></div>
            <div className="telemetry-item"><span>OUTPUT ERRORS</span><strong>{output.sendErrors.toLocaleString()}</strong></div>
            <div className="telemetry-item"><span>SCHEDULER TICKS</span><strong>{output.ticks.toLocaleString()}</strong></div>
            <div className="telemetry-item"><span>OUTPUT MODE</span><strong className="mode-value">{runtime.outputMode}</strong></div>
          </div>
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
            <div className="milestone-row done"><span className="check">✓</span><span>Tauri commands and native Rust bridge</span><span className="row-state">CONNECTED</span></div>
            <div className="milestone-row done"><span className="check">✓</span><span>Virtual multi-universe scheduler</span><span className="row-state">INTEGRATED</span></div>
            <div className="milestone-row"><span className="pending-mark">○</span><span>Art-Net / sACN operator configuration and discovery</span><span className="row-state">IN PROGRESS</span></div>
            <div className="milestone-row"><span className="pending-mark">○</span><span>Fixture Setup and Control workspaces</span><span className="row-state">PLANNED</span></div>
          </div>
        </section>

        <footer className="footer-note">
          <span>VIRTUAL OUTPUT ONLY — NO PHYSICAL DMX SIGNAL</span><span>Native bridge: {runtime.outputMode}</span>
        </footer>
      </section>
    </main>
  );
}
