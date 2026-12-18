import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

type RuntimeStatus = {
  application: string; version: string; phase: string;
  outputReady: boolean; outputMode: string; universes: number;
};
const initialStatus: RuntimeStatus = {
  application: "Open DMX", version: "0.1.0", phase: "Connecting to native core…",
  outputReady: false, outputMode: "Not configured", universes: 0,
};

export default function App() {
  const [status, setStatus] = useState(initialStatus);
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    let active = true;
    invoke<RuntimeStatus>("get_runtime_status").then((result) => {
      if (active) setStatus(result);
    }).catch((reason: unknown) => {
      if (active) {
        setError(reason instanceof Error ? reason.message : String(reason));
        setStatus((current) => ({ ...current, phase: "Native core unavailable" }));
      }
    });
    return () => { active = false; };
  }, []);

  return <main className="app-shell">
    <header className="topbar">
      <div className="brand"><div className="brand-mark">OD</div><div><div className="brand-name">OPEN DMX</div><div className="brand-caption">LIGHTING CONTROL</div></div></div>
      <div className="topbar-right"><span className="connection-dot"/><span>LOCAL SESSION</span><span className="version">v{status.version}</span></div>
    </header>
    <nav className="workspace-nav" aria-label="Workspaces">
      <button className="nav-item active" type="button">Overview</button>
      <button className="nav-item" type="button" disabled>Setup</button>
      <button className="nav-item" type="button" disabled>Control</button>
      <button className="nav-item" type="button" disabled>Touch</button>
      <span className="nav-note">WORKSPACES WILL BE ENABLED AS THEY ARE IMPLEMENTED</span>
    </nav>
    <section className="content">
      <div className="eyebrow">DEVELOPMENT BUILD / FOUNDATION</div>
      <div className="heading-row"><div><h1>Lighting control, built on a reliable core.</h1><p className="subtitle">The desktop shell is connected to the native Rust application layer.</p></div><span className="status-pill"><span className="status-dot"/> FOUNDATION</span></div>
      <section className="status-grid" aria-label="Application status">
        <article className="status-card"><div className="card-label">NATIVE CORE</div><div className="card-value">{error ? "Unavailable" : "Connected"}</div><div className="card-detail">{status.phase}</div></article>
        <article className="status-card"><div className="card-label">OUTPUT</div><div className="card-value">{status.outputReady ? "Ready" : "Not configured"}</div><div className="card-detail">No physical or network driver is active.</div></article>
        <article className="status-card"><div className="card-label">UNIVERSES</div><div className="card-value">{status.universes}</div><div className="card-detail">Dynamic multi-universe model is next.</div></article>
      </section>
      <section className="work-panel">
        <div className="panel-heading"><div><div className="card-label">PROJECT STATUS</div><h2>Foundation milestone</h2></div><span className="milestone-tag">M0 / IN PROGRESS</span></div>
        <div className="milestone-list">
          <div className="milestone-row done"><span className="check">✓</span><span>React + TypeScript application shell</span><span className="row-state">SCAFFOLDED</span></div>
          <div className="milestone-row done"><span className="check">✓</span><span>Tauri desktop boundary</span><span className="row-state">SCAFFOLDED</span></div>
          <div className="milestone-row done"><span className="check">✓</span><span>Rust workspace and domain crate</span><span className="row-state">SCAFFOLDED</span></div>
          <div className="milestone-row"><span className="pending-mark">○</span><span>Virtual multi-universe output and monitor</span><span className="row-state">NEXT</span></div>
          <div className="milestone-row"><span className="pending-mark">○</span><span>Art-Net and sACN output adapters</span><span className="row-state">PLANNED</span></div>
        </div>
      </section>
      <footer className="footer-note"><span>OUTPUT IS CURRENTLY DISABLED</span><span>{error ? `Bridge error: ${error}` : `Native bridge: ${status.outputMode}`}</span></footer>
    </section>
  </main>;
}
