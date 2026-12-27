import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import type { DragEvent } from "react";
import { invoke } from "@tauri-apps/api/core";
import type { Backend, Page, RuntimeStatus, OutputStatus, Profile, Patch, FixturePlacement, FixtureGroup, FixtureScene, SceneBank, EffectDefinition, ShowCue, TouchPage, Project, NetworkInterface, SerialPort, RenderedFrame, ControlValue, FeatureTab } from "./types";
import { parseMappings } from "./features/output/universe-mapping";
import { channelFeature } from "./features/programmer/channel-feature";
import { errorText } from "./shared/errors";
import { createSequentialPatchBatch } from "./features/setup/patching";
import { invertSelection, selectAll, selectEveryNth } from "./features/setup/stage-selection";
import { loadProjectDocument, saveProjectDocument, validateProjectDocument } from "./features/project/project-service";
import { useProjectDocument } from "./features/project/useProjectDocument";


const emptyOutput: OutputStatus = { running: false, driverState: "stopped", backend: "not-configured", framesReceived: 0, framesCoalesced: 0, framesRejected: 0, framesSent: 0, sendErrors: 0, ticks: 0, activeUniverses: 0, lastError: null, perUniverse: [] };
const emptyRuntime: RuntimeStatus = { application: "Open DMX", version: "0.1.0", phase: "Connecting to native core…", coreReady: false, outputReady: false, outputMode: "not-configured", universes: 0 };
const newProject = (name = "Untitled show"): Project => { const now = new Date().toISOString(); return { schema_version: 2, metadata: { id: crypto.randomUUID(), name, created_utc: now, modified_utc: now }, fixture_profiles: [], patches: [], fixture_layout: [], fixture_groups: [], scenes: [], scene_banks: [], effects: [], show_cues: [], touch_pages: [], show_tracks: [] }; };
const getUniverse = (patch: Patch) => patch.universe;
export default function App() {
  const projectController = useProjectDocument();
  const { project, dirty } = projectController;
  const [runtime, setRuntime] = useState(emptyRuntime);
  const [output, setOutput] = useState(emptyOutput);
  const [monitorFrames, setMonitorFrames] = useState<RenderedFrame[]>([]);
  const [isRecordingOutput, setIsRecordingOutput] = useState(false);
  const [recordedOutput, setRecordedOutput] = useState<{ elapsedMs: number; frames: RenderedFrame[] }[]>([]);
  const [replayingOutput, setReplayingOutput] = useState(false);
  const [page, setPage] = useState<Page>("overview");
  const [projectPath, setProjectPath] = useState("");
  const [projectName, setProjectName] = useState("Untitled show");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const [backend, setBackend] = useState<Backend>("virtual");
  const [artnetTarget, setArtnetTarget] = useState("192.168.1.50:6454");
  const [artnetMappings, setArtnetMappings] = useState("1=0");
  const [sacnSource, setSacnSource] = useState("Open DMX");
  const [sacnMappings, setSacnMappings] = useState("1=1");
  const [sacnPriority, setSacnPriority] = useState("100");
  const [usbPort, setUsbPort] = useState("");
  const [usbUniverse, setUsbUniverse] = useState("1");
  const [networkArmed, setNetworkArmed] = useState(false);
  const [interfaces, setInterfaces] = useState<NetworkInterface[]>([]);
  const [selectedInterface, setSelectedInterface] = useState("");
  const [nodes, setNodes] = useState<{ ip: string; short_name?: string; long_name?: string; mac_address?: string }[]>([]);
  const [ports, setPorts] = useState<SerialPort[]>([]);
  const [profileSelection, setProfileSelection] = useState("");
  const [modeSelection, setModeSelection] = useState("");
  const [patchUniverse, setPatchUniverse] = useState("1");
  const [patchAddress, setPatchAddress] = useState("1");
  const [patchCount, setPatchCount] = useState("1");
  const [selectedPatch, setSelectedPatch] = useState("");
  const [stageSelection, setStageSelection] = useState<string[]>([]);
  const [snapStage, setSnapStage] = useState(true);
  const [stageZoom, setStageZoom] = useState(100);
  const [patchView, setPatchView] = useState<"table" | "grid">("table");
  const [controlValues, setControlValues] = useState<Record<string, number>>({});
  const [activeControls, setActiveControls] = useState<Record<string, boolean>>({});
  const [selectedLogicalChannels, setSelectedLogicalChannels] = useState<Record<string, number>>({});
  const [selectedFeature, setSelectedFeature] = useState<FeatureTab>("ALL");
  const [preview, setPreview] = useState<RenderedFrame[]>([]);
  const [showAdvanced, setShowAdvanced] = useState(false);
  const [controlMode, setControlMode] = useState<"fixtures" | "manual">("fixtures");
  const [manualUniverse, setManualUniverse] = useState("1");
  const [manualPage, setManualPage] = useState(0);
  const [manualSlots, setManualSlots] = useState<number[]>(() => Array(512).fill(0));
  const [manualArmed, setManualArmed] = useState(false);
  const [groupName, setGroupName] = useState("New group");
  const [selectedGroup, setSelectedGroup] = useState("");
  const [groupMembers, setGroupMembers] = useState<string[]>([]);
  const [sceneName, setSceneName] = useState("Scene 1");
  const [selectedScene, setSelectedScene] = useState("");
  const [sceneBankName, setSceneBankName] = useState("Main");
  const [effectName, setEffectName] = useState("Dimmer pulse");
  const [effectKind, setEffectKind] = useState<EffectDefinition["kind"]>("value");
  const [effectAttribute, setEffectAttribute] = useState("");
  const [effectWaveform, setEffectWaveform] = useState<EffectDefinition["waveform"]>("sine");
  const [effectRate, setEffectRate] = useState(1);
  const [effectSize, setEffectSize] = useState(0.5);
  const [effectSpread, setEffectSpread] = useState(0);
  const [effectPlaying, setEffectPlaying] = useState(false);
  const [selectedSceneBank, setSelectedSceneBank] = useState("");
  const [showPlaybackArmed, setShowPlaybackArmed] = useState(false);
  const [showPlaying, setShowPlaying] = useState(false);
  const [cueName, setCueName] = useState("Cue 1");
  const [cueScene, setCueScene] = useState("");
  const [touchPageName, setTouchPageName] = useState("Main");
  const [selectedTouchPage, setSelectedTouchPage] = useState("");
  const [touchScene, setTouchScene] = useState("");
  const [touchLiveArmed, setTouchLiveArmed] = useState(false);
  const patchingRef = useRef(false);
  const playbackTokenRef = useRef(0);
  const effectPlaybackTokenRef = useRef(0);
  const monitorReplayTokenRef = useRef(0);
  const recordingStartedAtRef = useRef(0);
  const monitorFramesRef = useRef<RenderedFrame[]>([]);
  monitorFramesRef.current = monitorFrames;
  useEffect(() => () => { playbackTokenRef.current += 1; effectPlaybackTokenRef.current += 1; }, []);
  useEffect(() => { setEffectAttribute(""); }, [selectedPatch]);

  const refreshStatus = useCallback(async () => {
    const [r, o, frames] = await Promise.all([invoke<RuntimeStatus>("get_runtime_status"), invoke<OutputStatus>("get_output_status"), invoke<RenderedFrame[]>("get_output_monitor_frames")]);
    setRuntime(r); setOutput(o); setMonitorFrames(frames);
  }, []);
  useEffect(() => { let active = true; Promise.all([invoke<RuntimeStatus>("get_runtime_status"), invoke<OutputStatus>("get_output_status"), invoke<RenderedFrame[]>("get_output_monitor_frames")]).then(([r,o,frames]) => { if (active) { setRuntime(r); setOutput(o); setMonitorFrames(frames); } }).catch((e: unknown) => { if (active) { setError(errorText(e)); setRuntime((v) => ({ ...v, phase: "Native core unavailable" })); } }); return () => { active = false; }; }, []);
  useEffect(() => { if (!output.running) return; const timer = window.setInterval(() => { refreshStatus().catch((e: unknown) => setError(errorText(e))); }, 750); return () => window.clearInterval(timer); }, [output.running, refreshStatus]);
  useEffect(() => { if (!output.running) { monitorReplayTokenRef.current += 1; setReplayingOutput(false); setIsRecordingOutput(false); } }, [output.running]);

  useEffect(() => {
    if (!isRecordingOutput || !output.running) return;
    const timer = window.setInterval(() => {
      const frames = monitorFramesRef.current;
      if (!frames.length) return;
      setRecordedOutput((items) => [...items, { elapsedMs: Math.max(0, Math.round(performance.now() - recordingStartedAtRef.current)), frames: frames.map((frame) => ({ universe: frame.universe, slots: [...frame.slots] })) }].slice(-1000));
    }, 100);
    return () => window.clearInterval(timer);
  }, [isRecordingOutput, output.running]);

  async function replayRecordedOutput() {
    if (output.backend !== "virtual" || !output.running || !recordedOutput.length) return;
    if (!window.confirm("Replay the captured frame session to Virtual output? This will replace current Virtual universe levels.")) return;
    const token = ++monitorReplayTokenRef.current;
    setReplayingOutput(true);
    try {
      let previous = 0;
      for (const entry of recordedOutput) {
        if (token !== monitorReplayTokenRef.current) break;
        const wait = Math.max(0, Math.min(1000, entry.elapsedMs - previous));
        if (wait) await new Promise((resolve) => window.setTimeout(resolve, wait));
        for (const frame of entry.frames) {
          if (token !== monitorReplayTokenRef.current) break;
          await invoke("submit_virtual_replay_frame", { universe: frame.universe, slots: frame.slots });
        }
        previous = entry.elapsedMs;
      }
    } catch (error) { setError(errorText(error)); }
    finally { if (token === monitorReplayTokenRef.current) setReplayingOutput(false); }
  }

  function stopRecordedReplay() { monitorReplayTokenRef.current += 1; setReplayingOutput(false); }


  async function runCommand(action: () => Promise<unknown>, success?: string) {
    setBusy(true); setError(null); setNotice(null);
    try { await action(); await refreshStatus(); if (success) setNotice(success); }
    catch (e) { setError(errorText(e)); }
    finally { setBusy(false); }
  }
  function updateProject(next: Project) { projectController.updateProject(next); setPreview([]); }
  function resetProjectEditorState() {
    setControlValues({}); setActiveControls({}); setSelectedLogicalChannels({}); setPreview([]);
    setProfileSelection(""); setModeSelection(""); setSelectedPatch(""); setStageSelection([]);
    playbackTokenRef.current += 1; monitorReplayTokenRef.current += 1; setReplayingOutput(false); setIsRecordingOutput(false); setGroupMembers([]); setSelectedGroup(""); setSelectedScene(""); setSelectedSceneBank(""); setSceneBankName("Main"); setShowPlaybackArmed(false); setShowPlaying(false); setSceneName("Scene 1");
    setCueName("Cue 1"); setCueScene(""); setTouchPageName("Main"); setSelectedTouchPage(""); setTouchScene("");
    setControlMode("fixtures"); setManualUniverse("1"); setManualPage(0); setManualSlots(Array(512).fill(0));
    setManualArmed(false); setTouchLiveArmed(false); setShowAdvanced(false); setSelectedFeature("ALL");
  }
  function newProjectAction() {
    if (dirty && !window.confirm("Discard unsaved project changes and create a new project?")) return;
    const next = newProject(projectName.trim() || "Untitled show");
    projectController.replaceProject(next); setProjectPath(""); resetProjectEditorState(); setNotice("New project created.");
  }
  async function loadProject() {
    if (!projectPath.trim()) { setError("Enter the full path to a project JSON file."); return; }
    if (dirty && !window.confirm("Discard unsaved changes and open another project?")) return;
    const baseRevision = projectController.getRevision();
    await runCommand(async () => { const loaded = await loadProjectDocument<Project>(projectPath.trim()); await validateProjectDocument(loaded); if (projectController.getRevision() !== baseRevision) throw new Error("The active project changed while the file was loading. The loaded file was not applied; please retry."); projectController.replaceProject({ ...loaded, fixture_layout: loaded.fixture_layout ?? [], fixture_groups: loaded.fixture_groups ?? [], scenes: loaded.scenes ?? [], scene_banks: loaded.scene_banks ?? [], effects: loaded.effects ?? [], show_cues: loaded.show_cues ?? [], touch_pages: loaded.touch_pages ?? [], show_tracks: loaded.show_tracks ?? [] }); setProjectName(loaded.metadata.name); resetProjectEditorState(); setSelectedPatch(loaded.patches[0]?.id ?? ""); setProfileSelection(loaded.fixture_profiles[0]?.id ?? ""); }, "Project loaded and validated.");
  }
  async function saveProject() {
    if (!project) { setError("Create or open a project first."); return; }
    if (!projectPath.trim()) { setError("Enter a full destination path before saving."); return; }
    const document = { ...project, metadata: { ...project.metadata, name: projectName.trim() || project.metadata.name, modified_utc: new Date().toISOString() } };
    const baseRevision = projectController.getRevision();
    await runCommand(async () => { await validateProjectDocument(document); await saveProjectDocument(projectPath.trim(), document); if (projectController.getRevision() === baseRevision) { projectController.markSaved(document); } else { setNotice("The validated project snapshot was saved, but newer edits remain unsaved."); } });
  }
  async function importGdtf(file?: File) {
    if (!file) return;
    await runCommand(async () => {
      const base = project ?? newProject(projectName);
      const baseRevision = projectController.getRevision();
      const bytes = Array.from(new Uint8Array(await file.arrayBuffer()));
      const result = await invoke<{ data_version: string; profiles: Profile[]; warnings: string[] }>("import_gdtf_archive", { bytes, fileName: file.name });
      if (!result.profiles.length) throw new Error("The archive contained no fixture profiles supported by the current importer.");
      if (projectController.getRevision() !== baseRevision) throw new Error("The project changed while the fixture library was importing. No profiles were added; please retry.");
      const ids = new Set(base.fixture_profiles.map((p) => p.id));
      const imported = result.profiles.filter((p) => !ids.has(p.id));
      const next = { ...base, fixture_profiles: [...base.fixture_profiles, ...imported] };
      projectController.updateProject(next); setProfileSelection(imported[0]?.id ?? result.profiles[0].id);
      setNotice(`Imported ${imported.length} new profile(s) from ${file.name}. ${result.warnings.length} importer warning(s).`);
      if (result.warnings.length) setError(result.warnings.slice(0, 5).join("\n"));
    });
  }
  async function refreshHardware() {
    await runCommand(async () => {
      const [net, serial] = await Promise.all([invoke<NetworkInterface[]>("list_network_interfaces"), invoke<SerialPort[]>("list_serial_ports")]);
      setInterfaces(net); setPorts(serial);
      if (!selectedInterface) setSelectedInterface(net.find((n) => n.isUp && !n.isLoopback && n.ipv4Addresses.length)?.ipv4Addresses[0]?.ip ?? "");
      if (!usbPort && serial.length) setUsbPort(serial[0].portName);
    }, "Network interfaces and serial ports refreshed.");
  }
  async function discoverArtNet() {
    if (!selectedInterface) { setError("Select an active IPv4 interface first."); return; }
    const iface = interfaces.find((n) => n.ipv4Addresses.some((a) => a.ip === selectedInterface));
    const broadcast = iface?.ipv4Addresses.find((a) => a.ip === selectedInterface)?.broadcast ?? undefined;
    await runCommand(async () => { const found = await invoke<{ ip: string; short_name?: string; long_name?: string; mac_address?: string }[]>("discover_artnet", { interfaceIp: selectedInterface, broadcastIp: broadcast, timeoutMs: 1800 }); setNodes(found); }, "Art-Net discovery finished.");
  }
  async function addPatch() {
    if (patchingRef.current) return;
    if (!project) { setError("Create or open a project before patching fixtures."); return; }
    const baseProject = project;
    const baseRevision = projectController.getRevision();
    const profile = baseProject.fixture_profiles.find((p) => p.id === profileSelection);
    const mode = profile?.modes.find((m) => m.name === modeSelection);
    let universe = Number(patchUniverse), address = Number(patchAddress);
    const count = Number(patchCount);
    if (!profile || !mode) { setError("Select a fixture profile and mode."); return; }
    if (!Number.isInteger(universe) || universe < 1 || !Number.isInteger(address) || address < 1 || address > 512) { setError("Universe must be positive and the starting address must be between 1 and 512."); return; }
    if (!Number.isInteger(count) || count < 1 || count > 128) { setError("Fixture count must be between 1 and 128."); return; }
    if (!Number.isInteger(mode.footprint) || mode.footprint < 1 || mode.footprint > 512) { setError("The selected fixture mode has an invalid DMX footprint."); return; }
    const batch = createSequentialPatchBatch(profile.id, mode.name, mode.footprint, universe, address, count);
    const added: Patch[] = batch.patches;
    const next = { ...baseProject, patches: [...baseProject.patches, ...added] };
    patchingRef.current = true; setBusy(true); setError(null); setNotice(null);
    try {
      await validateProjectDocument(next);
      if (projectController.getRevision() !== baseRevision) throw new Error("The project changed while fixture patching was being validated. No fixtures were added; please retry.");
      updateProject(next); setSelectedPatch(added[0].id);
      setPatchUniverse(String(batch.nextUniverse)); setPatchAddress(String(batch.nextAddress));
      setNotice(`Patched ${added.length} fixture(s) sequentially. Review the universe map before saving.`);
    } catch (e) { setError(errorText(e)); }
    finally { patchingRef.current = false; setBusy(false); }
  }
  function removePatch(id: string) {
    if (!project || !window.confirm("Remove this fixture patch? It will also be removed from any fixture groups.")) return;
    updateProject({ ...project, patches: project.patches.filter((p) => p.id !== id), fixture_layout: project.fixture_layout.filter((placement) => placement.patch_id !== id), fixture_groups: project.fixture_groups.map((g) => ({ ...g, patch_ids: g.patch_ids.filter((patchId) => patchId !== id) })), scenes: project.scenes.map((scene) => ({ ...scene, values: scene.values.filter((value) => value.patch_id !== id) })) });
    if (selectedPatch === id) setSelectedPatch("");
    setGroupMembers((members) => members.filter((patchId) => patchId !== id));
    setStageSelection((members) => members.filter((patchId) => patchId !== id));
  }
  function setFixturePlacement(patchId: string, x: number, y: number) {
    if (!project) return;
    const placement = project.fixture_layout.find((item) => item.patch_id === patchId);
    const next: FixturePlacement = { patch_id: patchId, x: Math.max(500, Math.min(9_500, Math.round(x))), y: Math.max(500, Math.min(9_500, Math.round(y))), rotation_degrees: placement?.rotation_degrees ?? 0 };
    updateProject({ ...project, fixture_layout: [...project.fixture_layout.filter((item) => item.patch_id !== patchId), next] });
  }
  function alignStageSelection(mode: "left" | "center" | "distribute" | "top" | "middle" | "distribute-y") {
    if (!project || stageSelection.length < 2) return;
    const universePatches = project.patches.filter((patch) => patch.universe === Number(patchUniverse));
    const selected = universePatches.filter((patch) => stageSelection.includes(patch.id));
    if (selected.length < 2) return;
    const count = universePatches.length;
    const positions = selected.map((patch) => {
      const saved = project.fixture_layout.find((item) => item.patch_id === patch.id);
      const index = universePatches.findIndex((item) => item.id === patch.id);
      return {
        patch_id: patch.id,
        x: saved?.x ?? Math.round((((index % 6) + 0.5) / 6) * 10_000),
        y: saved?.y ?? Math.round(((Math.floor(index / 6) + 0.5) / Math.max(1, Math.ceil(count / 6))) * 10_000),
        rotation_degrees: saved?.rotation_degrees ?? 0,
      };
    });
    let next = positions;
    if (mode === "left") {
      const x = Math.min(...positions.map((item) => item.x));
      next = positions.map((item) => ({ ...item, x }));
    } else if (mode === "center") {
      const x = Math.round((Math.min(...positions.map((item) => item.x)) + Math.max(...positions.map((item) => item.x))) / 2);
      next = positions.map((item) => ({ ...item, x }));
    } else if (mode === "distribute") {
      const sorted = [...positions].sort((a, b) => a.x - b.x);
      const first = sorted[0].x, last = sorted[sorted.length - 1].x;
      next = sorted.map((item, index) => ({ ...item, x: Math.round(first + ((last - first) * index) / (sorted.length - 1)) }));
    } else if (mode === "top") {
      const y = Math.min(...positions.map((item) => item.y));
      next = positions.map((item) => ({ ...item, y }));
    } else if (mode === "middle") {
      const y = Math.round((Math.min(...positions.map((item) => item.y)) + Math.max(...positions.map((item) => item.y))) / 2);
      next = positions.map((item) => ({ ...item, y }));
    } else {
      const sorted = [...positions].sort((a, b) => a.y - b.y);
      const first = sorted[0].y, last = sorted[sorted.length - 1].y;
      next = sorted.map((item, index) => ({ ...item, y: Math.round(first + ((last - first) * index) / (sorted.length - 1)) }));
    }
    const ids = new Set(next.map((item) => item.patch_id));
    updateProject({ ...project, fixture_layout: [...project.fixture_layout.filter((item) => !ids.has(item.patch_id)), ...next] });
  }
  function rotateSelectedFixture() {
    if (!project || !selectedPatch) return;
    const current = project.fixture_layout.find((item) => item.patch_id === selectedPatch);
    const universePatches = project.patches.filter((patch) => patch.universe === Number(patchUniverse));
    const fallbackIndex = universePatches.findIndex((patch) => patch.id === selectedPatch);
    const fallbackX = Math.round((((fallbackIndex % 6) + 0.5) / 6) * 10_000);
    const fallbackY = Math.round(((Math.floor(fallbackIndex / 6) + 0.5) / Math.max(1, Math.ceil(universePatches.length / 6))) * 10_000);
    const next: FixturePlacement = { patch_id: selectedPatch, x: current?.x ?? fallbackX, y: current?.y ?? fallbackY, rotation_degrees: ((current?.rotation_degrees ?? 0) + 45) % 360 };
    updateProject({ ...project, fixture_layout: [...project.fixture_layout.filter((item) => item.patch_id !== selectedPatch), next] });
  }
  function dropFixtureOnStage(event: DragEvent<HTMLDivElement>) {
    event.preventDefault();
    if (!project) return;
    const patchId = event.dataTransfer.getData("application/x-open-dmx-fixture");
    const patch = project.patches.find((item) => item.id === patchId && item.universe === Number(patchUniverse));
    if (!patch) return;
    const bounds = event.currentTarget.getBoundingClientRect();
    const rawX = ((event.clientX - bounds.left) / bounds.width) * 10_000;
    const rawY = ((event.clientY - bounds.top) / bounds.height) * 10_000;
    const x = snapStage ? Math.round(rawX / 250) * 250 : rawX;
    const y = snapStage ? Math.round(rawY / 250) * 250 : rawY;
    setFixturePlacement(patchId, x, y);
  }

  function createFixtureGroup() {
    if (!project) { setError("Create or open a project first."); return; }
    const name = groupName.trim();
    if (!name) { setError("Enter a name for the fixture group."); return; }
    if (!groupMembers.length) { setError("Select at least one patched fixture for this group."); return; }
    const group: FixtureGroup = { id: crypto.randomUUID(), name, patch_ids: [...new Set(groupMembers)] };
    updateProject({ ...project, fixture_groups: [...project.fixture_groups, group] });
    setSelectedGroup(group.id); setGroupName("New group"); setGroupMembers([]);
  }
  function updateGroupMembers(groupId: string, patchId: string, checked: boolean) {
    if (!project) return;
    updateProject({ ...project, fixture_groups: project.fixture_groups.map((g) => g.id !== groupId ? g : { ...g, patch_ids: checked ? [...new Set([...g.patch_ids, patchId])] : g.patch_ids.filter((id) => id !== patchId) }) });
  }
  function removeFixtureGroup(groupId: string) {
    if (!project || !window.confirm("Delete this fixture group? Fixtures themselves will remain patched.")) return;
    updateProject({ ...project, fixture_groups: project.fixture_groups.filter((g) => g.id !== groupId) });
    if (selectedGroup === groupId) setSelectedGroup("");
  }
  function applySelectedLookToGroup() {
    if (!project || !selectedGroup || !selectedPatchData || !selectedMode) return;
    const group = project.fixture_groups.find((item) => item.id === selectedGroup);
    if (!group || group.patch_ids.length < 2) return;
    const sourceValues = selectedMode.channels.map((channel, channelIndex) => {
      const selectionKey = selectedPatchData.id + ":" + channelIndex;
      if (!activeControls[selectionKey]) return null;
      const logicalIndex = selectedLogicalChannels[selectionKey] ?? 0;
      const logical = channel.logical_channels[logicalIndex];
      if (!logical) return null;
      const key = selectionKey + ":" + logicalIndex;
      return { channelName: channel.name.trim().toLowerCase(), attribute: logical.attribute.trim().toLowerCase(), value: controlValues[key] ?? logical.default_value };
    }).filter((item): item is { channelName: string; attribute: string; value: number } => item !== null);
    if (!sourceValues.length) { setError("Activate at least one channel on the selected fixture before applying its look to the group."); return; }
    const nextValues = { ...controlValues };
    const nextActive = { ...activeControls };
    const nextLogical = { ...selectedLogicalChannels };
    let applied = 0;
    let skipped = 0;
    for (const patchId of group.patch_ids) {
      if (patchId === selectedPatchData.id) continue;
      const patch = project.patches.find((item) => item.id === patchId);
      const profile = patch && project.fixture_profiles.find((item) => item.id === patch.profile_id);
      const mode = profile && patch && profile.modes.find((item) => item.name === patch.mode_name);
      if (!patch || !mode) { skipped += sourceValues.length; continue; }
      for (const source of sourceValues) {
        const channelIndex = mode.channels.findIndex((channel) => channel.name.trim().toLowerCase() === source.channelName);
        const channel = mode.channels[channelIndex];
        const logicalIndex = channel?.logical_channels.findIndex((item) => item.attribute.trim().toLowerCase() === source.attribute) ?? -1;
        if (!channel || logicalIndex < 0) { skipped++; continue; }
        const selectionKey = patch.id + ":" + channelIndex;
        const key = selectionKey + ":" + logicalIndex;
        const maximum = channel.resolution === "sixteen_bit" ? 65535 : 255;
        nextValues[key] = Math.max(0, Math.min(maximum, source.value));
        nextLogical[selectionKey] = logicalIndex;
        nextActive[selectionKey] = true;
        applied++;
      }
    }
    setControlValues(nextValues);
    setSelectedLogicalChannels(nextLogical);
    setActiveControls(nextActive);
    setPreview([]);
    setNotice("Applied " + applied + " matching channel contribution(s) to the other fixtures in \"" + group.name + "\". " + skipped + " unmatched channel(s) were left untouched. OFF channels were not copied; active zero values remain active.");
  }
  function captureScene() {
    if (!project) { setError("Create or open a project first."); return; }
    if (!project.patches.length) { setError("Patch fixtures before capturing a scene."); return; }
    const name = sceneName.trim();
    if (!name) { setError("Enter a scene name."); return; }
    const scene: FixtureScene = { id: crypto.randomUUID(), name, values: controls.filter((item) => activeControls[item.patchId + ":" + item.channelIndex]).map((item) => ({ patch_id: item.patchId, channel_index: item.channelIndex, logical_channel_index: item.logicalChannelIndex, value: item.value })) };
    if (!scene.values.length) { setError("Activate at least one channel before capturing a scene."); return; }
    const bank = project.scene_banks.find((item) => item.id === selectedSceneBank) ?? project.scene_banks[0] ?? { id: crypto.randomUUID(), name: "Main", scene_ids: [] };
    const banks = project.scene_banks.some((item) => item.id === bank.id) ? project.scene_banks.map((item) => item.id === bank.id ? { ...item, scene_ids: [...item.scene_ids, scene.id] } : item) : [...project.scene_banks, { ...bank, scene_ids: [scene.id] }];
    updateProject({ ...project, scenes: [...project.scenes, scene], scene_banks: banks });
    setSelectedScene(scene.id); setSelectedSceneBank(bank.id); setSceneName("Scene " + (project.scenes.length + 2));
  }
  function createSceneBank() {
    if (!project) { setError("Create or open a project first."); return; }
    const name = sceneBankName.trim(); if (!name) { setError("Enter a scene bank name."); return; }
    const bank: SceneBank = { id: crypto.randomUUID(), name, scene_ids: [] };
    updateProject({ ...project, scene_banks: [...project.scene_banks, bank] }); setSelectedSceneBank(bank.id); setSceneBankName("New bank");
  }
  function assignSceneToBank(sceneId: string, bankId: string) {
    if (!project) return;
    const banks = project.scene_banks.map((bank) => ({ ...bank, scene_ids: bank.scene_ids.filter((id) => id !== sceneId) }));
    if (bankId) { const target = banks.find((bank) => bank.id === bankId); if (!target) return; target.scene_ids.push(sceneId); }
    updateProject({ ...project, scene_banks: banks }); setSelectedSceneBank(bankId);
  }
  function deleteSceneBank(bankId: string) {
    if (!project) return; const bank = project.scene_banks.find((item) => item.id === bankId);
    if (!bank || !window.confirm("Delete scene bank " + bank.name + "? Its scenes will remain unassigned.")) return;
    updateProject({ ...project, scene_banks: project.scene_banks.filter((item) => item.id !== bankId) }); if (selectedSceneBank === bankId) setSelectedSceneBank("");
  }
  function recallScene(sceneId: string) {
    if (!project) return;
    const scene = project.scenes.find((item) => item.id === sceneId);
    if (!scene) return;
    const values: Record<string, number> = {};
    const logical: Record<string, number> = {};
    const active: Record<string, boolean> = {};
    for (const item of scene.values) {
      const selectionKey = `${item.patch_id}:${item.channel_index}`;
      logical[selectionKey] = item.logical_channel_index;
      active[selectionKey] = true;
      values[`${selectionKey}:${item.logical_channel_index}`] = item.value;
    }
    setControlValues(values);
    setActiveControls(active);
    setSelectedLogicalChannels(logical);
    setSelectedScene(scene.id);
    setSelectedPatch(scene.values[0]?.patch_id ?? project.patches[0]?.id ?? "");
    setSelectedGroup("");
    setControlMode("fixtures");
    setPreview([]);
    setNotice(`Scene "${scene.name}" recalled into the programmer. No DMX was transmitted.`);
  }
  function deleteScene(sceneId: string) {
    if (!project) return;
    if (project.show_cues.some((cue) => cue.scene_id === sceneId) || project.touch_pages.some((page) => page.buttons.some((button) => button.scene_id === sceneId))) { setError("Remove show cues and Touch buttons referencing this scene before deleting it."); return; }
    if (!window.confirm("Delete this saved scene snapshot?")) return;
    updateProject({ ...project, scenes: project.scenes.filter((scene) => scene.id !== sceneId), scene_banks: project.scene_banks.map((bank) => ({ ...bank, scene_ids: bank.scene_ids.filter((id) => id !== sceneId) })) });
    if (selectedScene === sceneId) setSelectedScene("");
  }


  async function startEffectPlayback() {
    if (!project || !output.running || outputFaulted) { setError("Start a healthy output backend before live effects."); return; }
    const activeEffects = project.effects.filter((effect) => effect.enabled);
    if (!activeEffects.length) { setError("Enable at least one saved effect before starting live effects."); return; }
    if (!window.confirm("Start live effects? Enabled effects will override matching programmer channels and transmit continuously to the active DMX output.")) return;
    const token = ++effectPlaybackTokenRef.current;
    const startedProjectId = project.metadata.id;
    const startedAt = performance.now();
    setEffectPlaying(true); setError(null); setNotice("Live effects are running. Effect channels take precedence over programmer values.");
    try {
      while (effectPlaybackTokenRef.current === token) {
        const liveStatus = await invoke<OutputStatus>("get_output_status");
        if (!liveStatus.running || liveStatus.driverState !== "running") throw new Error("Output stopped or faulted. Live effects were cancelled.");
        const currentProject = liveProjectRef.current;
        if (!currentProject || currentProject.metadata.id !== startedProjectId) throw new Error("The active project changed. Live effects were cancelled.");
        const currentEffects = currentProject.effects.filter((effect) => effect.enabled);
        if (!currentEffects.length) break;
        await invoke("render_and_submit_effect_controls", {
          profiles: currentProject.fixture_profiles,
          patches: currentProject.patches,
          controls: liveControlsRef.current.map((item) => ({ patchId: item.patchId, channelIndex: item.channelIndex, logicalChannelIndex: item.logicalChannelIndex, value: item.value })),
          effects: currentEffects,
          elapsedSeconds: (performance.now() - startedAt) / 1000,
        });
        await new Promise<void>((resolve) => window.setTimeout(resolve, 40));
      }
    } catch (reason) {
      setError(errorText(reason));
      setNotice("Live effects stopped after an output/evaluation error.");
    } finally {
      if (effectPlaybackTokenRef.current === token) {
        effectPlaybackTokenRef.current += 1;
        setEffectPlaying(false);
      }
    }
  }

  function stopEffectPlayback() {
    effectPlaybackTokenRef.current += 1;
    setEffectPlaying(false);
    setNotice("Live effects stopped. The last submitted look remains on output.");
  }

  function createValueEffect() {
    if (!project || !selectedPatchData || !selectedMode) { setError("Select a patched fixture before creating an effect."); return; }
    const attribute = effectAttribute || selectedMode.channels.flatMap((channel) => channel.logical_channels.map((logical) => logical.attribute)).find((item) => item.trim());
    if (!attribute) { setError("The selected fixture has no logical attributes to animate."); return; }
    const effect: EffectDefinition = {
      id: crypto.randomUUID(), name: effectName.trim() || "Value effect", kind: effectKind,
      target_patch_ids: [selectedPatchData.id], attribute, waveform: effectWaveform,
      rate_hz: Math.max(0, Math.min(20, effectRate)), phase_cycles: 0,
      fixture_phase_spread_cycles: Math.max(-4, Math.min(4, effectSpread)),
      center: 0.5, size: Math.max(0, Math.min(1, effectSize)), enabled: false,
    };
    updateProject({ ...project, effects: [...project.effects, effect] });
    setNotice("Effect saved. It is disabled until live effect playback is implemented and explicitly enabled.");
    setEffectName("Value effect " + (project.effects.length + 2));
  }
  function toggleEffect(effectId: string) {
    if (!project) return;
    updateProject({ ...project, effects: project.effects.map((effect) => effect.id === effectId ? { ...effect, enabled: !effect.enabled } : effect) });
  }
  function deleteEffect(effectId: string) {
    if (!project || !window.confirm("Delete this saved effect definition?")) return;
    updateProject({ ...project, effects: project.effects.filter((effect) => effect.id !== effectId) });
  }

  function createShowTrack() {
    if (!project) return;
    const track = { id: crypto.randomUUID(), name: `Track ${project.show_tracks.length + 1}`, clips: [] };
    updateProject({ ...project, show_tracks: [...project.show_tracks, track] });
  }

  function addCueToTimelineTrack(trackId: string, cueId: string) {
    if (!project) return;
    const cue = project.show_cues.find((item) => item.id === cueId);
    if (!cue) return;
    const track = project.show_tracks.find((item) => item.id === trackId);
    if (!track) return;
    const startMs = track.clips.reduce((end, clip) => Math.max(end, clip.start_ms + clip.duration_ms), 0);
    const clip = { id: crypto.randomUUID(), scene_id: cue.scene_id, start_ms: startMs, duration_ms: cue.duration_ms, fade_in_ms: cue.fade_ms };
    updateProject({ ...project, show_tracks: project.show_tracks.map((item) => item.id === trackId ? { ...item, clips: [...item.clips, clip] } : item) });
  }

  function removeTimelineClip(trackId: string, clipId: string) {
    if (!project) return;
    updateProject({ ...project, show_tracks: project.show_tracks.map((track) => track.id === trackId ? { ...track, clips: track.clips.filter((clip) => clip.id !== clipId) } : track) });
  }

  function addShowCue() {
    if (!project) { setError("Create or open a project first."); return; }
    const scene = project.scenes.find((item) => item.id === cueScene);
    const name = cueName.trim();
    if (!scene || !name) { setError("Choose a saved scene and enter a cue name."); return; }
    const cue: ShowCue = { id: crypto.randomUUID(), name, scene_id: scene.id, duration_ms: 5000, fade_ms: 1000 };
    updateProject({ ...project, show_cues: [...project.show_cues, cue] });
    setCueName("Cue " + (project.show_cues.length + 2));
  }
  function updateShowCue(cueId: string, patch: Partial<ShowCue>) {
    if (!project) return;
    updateProject({ ...project, show_cues: project.show_cues.map((cue) => cue.id === cueId ? { ...cue, ...patch } : cue) });
  }
  function moveShowCue(cueId: string, direction: -1 | 1) {
    if (!project) return;
    const index = project.show_cues.findIndex((cue) => cue.id === cueId);
    const target = index + direction;
    if (index < 0 || target < 0 || target >= project.show_cues.length) return;
    const cues = [...project.show_cues];
    [cues[index], cues[target]] = [cues[target], cues[index]];
    updateProject({ ...project, show_cues: cues });
  }
  function deleteShowCue(cueId: string) {
    if (!project || !window.confirm("Remove this cue from the show sequence?")) return;
    updateProject({ ...project, show_cues: project.show_cues.filter((cue) => cue.id !== cueId) });
  }
  const selectedPatchData = project?.patches.find((p) => p.id === selectedPatch);
  const selectedProfile = project?.fixture_profiles.find((p) => p.id === selectedPatchData?.profile_id);
  const selectedMode = selectedProfile?.modes.find((m) => m.name === selectedPatchData?.mode_name);
  const controls: ControlValue[] = useMemo(() => {
    if (!project) return [];
    return project.patches.flatMap((patch) => {
      const profile = project.fixture_profiles.find((p) => p.id === patch.profile_id);
      const mode = profile?.modes.find((m) => m.name === patch.mode_name);
      if (!mode) return [];
      return mode.channels.map((channel, index) => {
        const selectionKey = `${patch.id}:${index}`;
        const logical_channel_index = selectedLogicalChannels[selectionKey] ?? 0;
        const key = `${patch.id}:${index}:${logical_channel_index}`;
        return { patchId: patch.id, channelIndex: index, logicalChannelIndex: logical_channel_index, value: controlValues[key] ?? channel.logical_channels[logical_channel_index]?.default_value ?? 0 };
      }).filter((item) => activeControls[`${item.patchId}:${item.channelIndex}`]);
    });
  }, [project, controlValues, selectedLogicalChannels, activeControls]);
  const liveControlsRef = useRef<ControlValue[]>(controls);
  liveControlsRef.current = controls;
  const liveProjectRef = useRef<Project | null>(project);
  liveProjectRef.current = project;
  async function renderPreview(live: boolean) {
    if (!project || !project.patches.length) { setError("Patch at least one fixture before rendering controls."); return; }
    await runCommand(async () => {
      const args = { profiles: project.fixture_profiles, patches: project.patches, controls };
      const frames = live ? null : await invoke<RenderedFrame[]>("render_fixture_controls", args);
      if (live) { const universes = await invoke<number[]>("render_and_submit_fixture_controls", args); setNotice(`Queued fixture frames for universe(s): ${universes.join(", ")}.`); }
      else { setPreview(frames ?? []); setNotice("Offline fixture preview rendered. No DMX data was transmitted."); }
    });
  }
  async function startOutput() {
    await runCommand(async () => {
      if (backend === "virtual") await invoke("start_virtual_output");
      else if (backend === "artnet") {
        if (!networkArmed) throw new Error("Confirm network output before starting.");
        await invoke("start_artnet_output", { target: artnetTarget, mappings: parseMappings(artnetMappings), useSequence: true, confirmedNetworkOutput: true });
      } else if (backend === "sacn") {
        if (!networkArmed) throw new Error("Confirm network output before starting.");
        const priority = Number(sacnPriority);
        if (!Number.isInteger(priority) || priority < 0 || priority > 200) throw new Error("sACN priority must be from 0 to 200.");
        await invoke("start_sacn_output", { sourceName: sacnSource, interfaceIp: selectedInterface || null, mappings: parseMappings(sacnMappings), priority, previewData: false, confirmedNetworkOutput: true });
      } else {
        if (!usbPort || !networkArmed) throw new Error("Select a serial port and confirm physical output.");
        const universe = Number(usbUniverse);
        if (!Number.isInteger(universe) || universe < 1) throw new Error("USB output universe must be a positive integer.");
        await invoke("start_enttec_pro_output", { portName: usbPort, universe, confirmedPhysicalOutput: true });
      }
    }, "Output backend started.");
  }
  async function submitManualFrame() {
    if (!manualArmed) { setError("Confirm the full-frame warning before submitting manual DMX."); return; }
    const universe = Number(manualUniverse);
    if (!Number.isInteger(universe) || universe < 1) { setError("Universe must be a positive integer."); return; }
    if (!window.confirm(`Submit all 512 DMX slots to universe ${universe}? This replaces the complete output state for that universe, including any fixture-programmer values.`)) return;
    await runCommand(async () => {
      await invoke("submit_dmx_frame", { universe, slots: manualSlots });
      setManualArmed(false);
    }, "Manual DMX full frame submitted.");
  }

  async function sendTestFrame() {
    if (backend !== "virtual" || output.backend !== "virtual") {
      setError("The diagnostic test frame is restricted to the Virtual backend. Use a patched fixture and an intentional live submission to test physical output.");
      return;
    }
    await runCommand(async () => {
      const slots = Array.from({ length: 512 }, () => 0);
      slots[0] = 255; slots[1] = 128; slots[2] = 64;
      await invoke("submit_dmx_frame", { universe: 1, slots });
    }, "Virtual diagnostic frame queued. No physical DMX or network output was used.");
  }

  function interpolateSceneControls(from: ControlValue[], to: ControlValue[], elapsed: number, fade: number, defaults: Map<string, number>): ControlValue[] {
    const key = (item: ControlValue) => item.patchId + ":" + item.channelIndex;
    const starts = new Map(from.map((item) => [key(item), item]));
    const targets = new Map(to.map((item) => [key(item), item]));
    const ids = new Set([...starts.keys(), ...targets.keys()]);
    const progress = fade <= 0 ? 1 : Math.max(0, Math.min(1, elapsed / fade));
    return [...ids].map((id) => {
      const target = targets.get(id) ?? starts.get(id)!;
      const start = starts.get(id) ?? { ...target, value: defaults.get(id) ?? target.value };
      const destination = target;
      return { ...destination, value: Math.round(start.value + (destination.value - start.value) * progress) };
    });
  }
  function stopShowSequence() {
    playbackTokenRef.current += 1; setShowPlaying(false); setShowPlaybackArmed(false);
    setNotice("Show playback stopped. The last submitted look remains on output; use STOP OUTPUT for the driver stop action.");
  }
  async function playShowSequence() {
    if (!project || !project.show_cues.length) { setError("Add at least one cue before starting show playback."); return; }
    if (!showPlaybackArmed || !output.running || outputFaulted) { setError("Arm show playback and start a healthy output backend first."); return; }
    if (!window.confirm("Start live show playback? This transmits the cue sequence to the active DMX output.")) return;
    const token = ++playbackTokenRef.current; setShowPlaying(true); setError(null); setNotice("Live show playback started.");
    let current = controls.map((item) => ({ ...item }));
    const wait = (ms: number) => new Promise<void>((resolve) => window.setTimeout(resolve, ms));
    try {
      for (const cue of project.show_cues) {
        if (playbackTokenRef.current !== token) return;
        const scene = project.scenes.find((item) => item.id === cue.scene_id);
        if (!scene) throw new Error("Cue " + cue.name + " references a missing scene.");
        const target: ControlValue[] = scene.values.map((item) => ({ patchId: item.patch_id, channelIndex: item.channel_index, logicalChannelIndex: item.logical_channel_index, value: item.value }));
        const defaults = new Map<string, number>();
        for (const item of target) {
          const patch = project.patches.find((candidate) => candidate.id === item.patchId);
          const profile = patch && project.fixture_profiles.find((candidate) => candidate.id === patch.profile_id);
          const mode = profile && patch && profile.modes.find((candidate) => candidate.name === patch.mode_name);
          const logical = mode?.channels[item.channelIndex]?.logical_channels[item.logicalChannelIndex];
          if (logical) defaults.set(item.patchId + ":" + item.channelIndex, logical.default_value);
        }
        const started = Date.now(); let elapsed = 0;
        do {
          if (playbackTokenRef.current !== token) return;
          const frame = interpolateSceneControls(current, target, elapsed, cue.fade_ms, defaults);
          await invoke("render_and_submit_fixture_controls", { profiles: project.fixture_profiles, patches: project.patches, controls: frame });
          current = frame;
          if (cue.fade_ms === 0 || elapsed >= cue.fade_ms) break;
          await wait(Math.min(40, cue.fade_ms - elapsed)); elapsed = Math.min(cue.fade_ms, Date.now() - started);
        } while (true);
        const hold = Math.max(0, cue.duration_ms - cue.fade_ms);
        let held = 0;
        while (held < hold && playbackTokenRef.current === token) {
          const slice = Math.min(40, hold - held);
          await wait(slice);
          held += slice;
        }
      }
      if (playbackTokenRef.current === token) setNotice("Show sequence completed. The final cue remains on output.");
    } catch (e) { if (playbackTokenRef.current === token) setError("Show playback stopped: " + errorText(e)); }
    finally { if (playbackTokenRef.current === token) { setShowPlaying(false); setShowPlaybackArmed(false); } }
  }
  function createTouchPage() {
    if (!project) { setError("Create or open a project first."); return; }
    const name = touchPageName.trim();
    if (!name) { setError("Enter a page name."); return; }
    const page: TouchPage = { id: crypto.randomUUID(), name, buttons: [] };
    updateProject({ ...project, touch_pages: [...project.touch_pages, page] });
    setSelectedTouchPage(page.id);
    setTouchPageName("New page");
  }
  function addTouchButton() {
    if (!project) return;
    if (!selectedTouchPage || !project.scenes.some((scene) => scene.id === touchScene)) { setError("Select a Touch page and a saved scene."); return; }
    const scene = project.scenes.find((item) => item.id === touchScene)!;
    updateProject({ ...project, touch_pages: project.touch_pages.map((page) => page.id === selectedTouchPage ? { ...page, buttons: [...page.buttons, { id: crypto.randomUUID(), label: scene.name, scene_id: scene.id }] } : page) });
  }
  function removeTouchButton(buttonId: string) {
    if (!project) return;
    updateProject({ ...project, touch_pages: project.touch_pages.map((page) => ({ ...page, buttons: page.buttons.filter((button) => button.id !== buttonId) })) });
  }
  function deleteTouchPage(pageId: string) {
    if (!project || !window.confirm("Delete this Touch page and its buttons? Saved scenes will remain.")) return;
    updateProject({ ...project, touch_pages: project.touch_pages.filter((page) => page.id !== pageId) });
    if (selectedTouchPage === pageId) setSelectedTouchPage("");
  }
  async function triggerTouchScene(sceneId: string) {
    if (!project) return;
    const scene = project.scenes.find((item) => item.id === sceneId);
    if (!scene) { setError("This Touch button references a missing scene."); return; }
    if (touchLiveArmed) {
      if (!output.running || outputFaulted) { setError("Start a healthy output backend before enabling live Touch triggers."); return; }
      await runCommand(async () => {
        await invoke("render_and_submit_fixture_controls", { profiles: project.fixture_profiles, patches: project.patches, controls: scene.values.map((item) => ({ patchId: item.patch_id, channelIndex: item.channel_index, logicalChannelIndex: item.logical_channel_index, value: item.value })) });
      }, `Touch scene "${scene.name}" submitted to the active output.`);
      return;
    }
    const values: Record<string, number> = {};
    const logical: Record<string, number> = {};
    const active: Record<string, boolean> = {};
    for (const item of scene.values) {
      const selectionKey = `${item.patch_id}:${item.channel_index}`;
      logical[selectionKey] = item.logical_channel_index;
      active[selectionKey] = true;
      values[`${selectionKey}:${item.logical_channel_index}`] = item.value;
    }
    setControlValues(values);
    setActiveControls(active);
    setSelectedLogicalChannels(logical);
    setSelectedPatch(scene.values[0]?.patch_id ?? project.patches[0]?.id ?? "");
    setNotice(`Touch scene "${scene.name}" loaded into the programmer. No DMX was transmitted.`);
  }
  const outputFaulted = output.driverState === "faulted";
  const pageTitle = page === "overview" ? "OVERVIEW" : page === "setup" ? "SETUP" : page === "control" ? "CONTROL" : page === "show" ? "SHOW BUILDER" : "TOUCH";
  const projectLabel = project ? project.metadata.name : "No project open";

  return <div className="app-shell">
    <header className="app-toolbar">
      <div className="brand"><div className="brand-symbol">OD</div><div className="brand-name">OPEN DMX <span>LIGHTING CONTROL</span></div></div>
      <div className="toolbar-divider" />
      <div className="project-name"><span>PROJECT</span><strong>{projectLabel}{dirty ? " •" : ""}</strong></div>
      <nav className="workspace-tabs" aria-label="Primary workspaces">
        {(["setup","control","show","touch"] as Page[]).map((item) => <button key={item} type="button" className={page === item ? "active" : ""} aria-current={page === item ? "page" : undefined} onClick={() => setPage(item)}>{item === "show" ? "SHOW BUILDER" : item.toUpperCase()}</button>)}
      </nav>
      <div className="toolbar-spacer" />
      <button className="output-chip" type="button" onClick={() => setPage("overview")} title="Open output and device settings"><i className={outputFaulted ? "fault" : output.running ? "ready" : ""} />{outputFaulted ? "OUTPUT FAULT" : output.running ? `OUTPUT · ${output.backend.toUpperCase()}` : "OUTPUT OFF"}</button>
      <div className="toolbar-status"><i className={runtime.coreReady ? "lamp ready" : "lamp"} />{runtime.coreReady ? "CORE READY" : "CORE STARTING"}</div>
      <div className="toolbar-version">v{runtime.version}</div>
    </header>
    <div className="app-body">
      <main className="work-area">
        <div className="page-toolbar"><div className="page-title"><span>OPEN DMX</span><b>/</b><strong>{pageTitle}</strong></div><div className="page-actions"><span className="connection-copy">{runtime.phase}</span><button className="small-button" type="button" onClick={() => runCommand(refreshStatus)} disabled={busy}>Refresh status</button></div></div>
        <div className="workspace-intro">
          <div className="workspace-intro-copy">
            <strong>{page === "overview" ? "Output and system status" : page === "setup" ? "Get your show ready" : page === "control" ? "Control your fixtures" : page === "show" ? "Build your lighting sequence" : "Simple controls for the operator"}</strong>
            <span>{page === "overview" ? "Choose an output driver, check its settings, and monitor the DMX signal." : page === "setup" ? "Create a project, add fixture profiles, then patch each fixture to its DMX address." : page === "control" ? "Select fixtures or groups, adjust their channels, and save looks as scenes." : page === "show" ? "Put saved scenes in order and set the timing for each cue." : "Create large, clear buttons that make saved scenes easy to trigger."}</span>
          </div>
          <span className="workspace-project-state">{project ? (dirty ? "UNSAVED CHANGES" : "PROJECT READY") : "NO PROJECT OPEN"}</span>
        </div>
        {error && <div className="global-message is-error" role="alert"><strong>Needs attention</strong><span>{error}</span><button type="button" onClick={() => setError(null)} aria-label="Dismiss error">×</button></div>}
        {notice && <div className="global-message is-notice" role="status"><span>{notice}</span><button type="button" onClick={() => setNotice(null)} aria-label="Dismiss message">×</button></div>}

        {page === "overview" && <>
          <div className="console-layout">
            <section className="main-console">
              <div className="section-heading"><div><span className="section-label">OUTPUT SYSTEM</span><h1>DMX output</h1></div><div className={outputFaulted ? "running-label is-faulted" : output.running ? "running-label is-running" : "running-label"}><i />{outputFaulted ? "FAULTED" : output.running ? "RUNNING" : "STOPPED"}</div></div>
              <div className="output-selector"><span className="form-caption">OUTPUT DRIVER</span><div className="driver-options" role="group" aria-label="Output driver">{(["virtual","artnet","sacn","enttec"] as Backend[]).map((v) => <button key={v} type="button" className={backend === v ? "driver-option selected" : "driver-option"} disabled={busy || output.running} onClick={() => { setBackend(v); setNetworkArmed(false); }}>{v === "enttec" ? "USB Pro" : v === "sacn" ? "sACN" : v === "artnet" ? "Art-Net" : "Virtual"}</button>)}</div></div>
              <div className="configuration">
                <div className="configuration-heading"><span>CONFIGURATION</span><span>{backend === "virtual" ? "NO NETWORK TRANSMISSION" : backend === "artnet" ? "ART-NET · UDP 6454" : backend === "sacn" ? "E1.31 · sACN" : "ENTTEC DMX USB PRO"}</span></div>
                {backend === "virtual" && <div className="info-row"><span className="info-mark">i</span><p>Virtual output keeps submitted frames in memory. It does not transmit to physical fixtures.</p></div>}
                {backend === "artnet" && <><label className="form-row"><span>Target address</span><input value={artnetTarget} disabled={busy || output.running} onChange={(e) => setArtnetTarget(e.target.value)} /></label><label className="form-row"><span>Universe mapping</span><input value={artnetMappings} disabled={busy || output.running} onChange={(e) => setArtnetMappings(e.target.value)} /></label><div className="warning-row"><strong>NETWORK OUTPUT</strong><span>ArtDmx unicast will be sent to this target. Discovery is a separate operator action.</span></div><label className="confirm-row"><input type="checkbox" checked={networkArmed} disabled={busy || output.running} onChange={(e) => setNetworkArmed(e.target.checked)} /><span>I checked the target and universe mapping.</span></label></>}
                {backend === "sacn" && <><label className="form-row"><span>Source name</span><input value={sacnSource} disabled={busy || output.running} onChange={(e) => setSacnSource(e.target.value)} /></label><label className="form-row"><span>Universe mapping</span><input value={sacnMappings} disabled={busy || output.running} onChange={(e) => setSacnMappings(e.target.value)} /></label><label className="form-row"><span>Priority</span><input type="number" min="0" max="200" value={sacnPriority} disabled={busy || output.running} onChange={(e) => setSacnPriority(e.target.value)} /></label><div className="mapping-hint">Optional interface binding uses the selected IPv4 interface from Setup.</div><div className="warning-row"><strong>NETWORK OUTPUT</strong><span>sACN packets will be transmitted using the configured source identity.</span></div><label className="confirm-row"><input type="checkbox" checked={networkArmed} disabled={busy || output.running} onChange={(e) => setNetworkArmed(e.target.checked)} /><span>I checked the source and universe mapping.</span></label></>}
                {backend === "enttec" && <><label className="form-row"><span>Serial device</span><select value={usbPort} disabled={busy || output.running} onChange={(e) => setUsbPort(e.target.value)}><option value="">Select a serial port</option>{ports.map((p) => <option key={p.portName} value={p.portName}>{p.portName} · {p.portType}</option>)}</select></label><label className="form-row"><span>Application universe</span><input type="number" min="1" value={usbUniverse} disabled={busy || output.running} onChange={(e) => setUsbUniverse(e.target.value)} /></label><div className="warning-row"><strong>PHYSICAL OUTPUT</strong><span>This driver supports the buffered ENTTEC DMX USB Pro protocol (70304), not ENTTEC Open DMX USB.</span></div><label className="confirm-row"><input type="checkbox" checked={networkArmed} disabled={busy || output.running} onChange={(e) => setNetworkArmed(e.target.checked)} /><span>I have verified the device and physical fixture line.</span></label></>}
              </div>
              <div className="output-controls"><button className="action-button start" type="button" onClick={startOutput} disabled={busy || output.running || (backend !== "virtual" && !networkArmed)}>{busy ? "PLEASE WAIT…" : "START OUTPUT"}</button><button className="action-button" type="button" onClick={sendTestFrame} disabled={busy || !output.running || backend !== "virtual" || output.backend !== "virtual"} title="Diagnostic only: sends a test frame to the Virtual backend.">VIRTUAL TEST FRAME</button><button className="action-button stop" type="button" onClick={() => runCommand(async () => { playbackTokenRef.current += 1; effectPlaybackTokenRef.current += 1; monitorReplayTokenRef.current += 1; setReplayingOutput(false); setIsRecordingOutput(false); setEffectPlaying(false); setShowPlaying(false); setShowPlaybackArmed(false); await invoke("stop_output"); setNetworkArmed(false); setManualArmed(false); }, "Output stopped.")} disabled={busy || !output.running}>STOP OUTPUT</button><button className="small-button" type="button" onClick={refreshHardware} disabled={busy}>Refresh devices</button></div>
              {output.lastError && <div className="error-message"><strong>Output warning</strong><span>{output.lastError}</span></div>}
            </section>
            <aside className="monitor-panel"><div className="monitor-heading"><span className="section-label">ENGINE MONITOR</span><h2>Live status</h2></div>
              {([["Output state",outputFaulted ? "Faulted" : output.running ? "Active" : "Stopped"],["Driver",output.running ? output.backend : "—"],["Active universes",output.activeUniverses],["Scheduler ticks",output.ticks.toLocaleString()],["Frames submitted",output.framesSent.toLocaleString()],["Frames received",output.framesReceived.toLocaleString()],["Coalesced",output.framesCoalesced.toLocaleString()],["Rejected",output.framesRejected.toLocaleString()],["Send errors",output.sendErrors.toLocaleString()]] as [string,string|number][]).map(([label,value]) => <div className="monitor-state" key={label}><span>{label}</span><strong className={label === "Send errors" && output.sendErrors ? "state-error" : ""}>{value}</strong></div>)}
              <div className="monitor-footnote">Counters describe scheduler/driver submissions, not independently verified light output.</div>
            </aside>
          </div>
          <section className="console-panel dmx-monitor-panel"><div className="dmx-record-toolbar"><button className="small-button" type="button" disabled={!output.running || replayingOutput} onClick={() => { if (isRecordingOutput) setIsRecordingOutput(false); else { recordingStartedAtRef.current = performance.now(); setRecordedOutput([]); setIsRecordingOutput(true); } }}>{isRecordingOutput ? "STOP RECORDING" : "RECORD SESSION"}</button><button className="small-button" type="button" disabled={output.backend !== "virtual" || !output.running || !recordedOutput.length || replayingOutput} onClick={() => void replayRecordedOutput()}>REPLAY TO VIRTUAL</button><button className="small-button" type="button" disabled={!replayingOutput} onClick={stopRecordedReplay}>STOP REPLAY</button><span>{recordedOutput.length} / 1000 snapshots{isRecordingOutput ? " · RECORDING" : ""}</span></div><div className="panel-title"><div><span className="section-label">LIVE OUTPUT</span><h2>DMX level monitor</h2></div><span>{monitorFrames.length} ACTIVE UNIVERSES</span></div>{monitorFrames.length ? <div className="dmx-monitor-universes">{monitorFrames.map((frame) => <div className="dmx-monitor-universe" key={frame.universe}><strong>U{frame.universe}</strong><div className="dmx-level-grid">{frame.slots.map((value,index) => <div className="dmx-level-cell" key={index} title={`Universe ${frame.universe} · Channel ${index+1}: ${value}`}><span>{index+1}</span><i style={{ height: `${value/255*100}%` }} /><b>{value}</b></div>)}</div></div>)}</div> : <p className="subtle-copy">Start an output and submit fixture or manual DMX values to see the latest scheduler-held levels here. This software snapshot is not an electrical DMX analyser.</p>}</section><section className="universe-section"><div className="table-heading"><div><span className="section-label">OUTPUT DIAGNOSTICS</span><h2>Universe activity</h2></div><span>{output.perUniverse.length} ACTIVE ENTRIES</span></div>{output.perUniverse.length ? <table><thead><tr><th>UNIVERSE</th><th>SUCCESSFUL SUBMISSIONS</th><th>ERRORS</th><th>LAST ERROR</th></tr></thead><tbody>{output.perUniverse.map((item) => <tr key={item.universe}><td>U{item.universe}</td><td>{item.framesSent.toLocaleString()}</td><td className={item.sendErrors ? "state-error" : ""}>{item.sendErrors}</td><td className="last-error">{item.lastError ?? "—"}</td></tr>)}</tbody></table> : <div className="empty-table">No active universe output. Start an output driver to see activity here.</div>}</section>
        </>}

        {page === "setup" && <div className="setup-workspace">
          <section className="console-panel"><div className="panel-title"><div><span className="section-label">PROJECT</span><h1>Project workspace</h1></div><span className={dirty ? "dirty-indicator" : "clean-indicator"}>{dirty ? "UNSAVED CHANGES" : "SAVED"}</span></div>
            <div className="inline-form"><label>Project name<input value={projectName} onChange={(e) => { setProjectName(e.target.value); if (project) updateProject({ ...project, metadata: { ...project.metadata, name: e.target.value } }); }} /></label><label>Project file path<input value={projectPath} onChange={(e) => setProjectPath(e.target.value)} placeholder="C:\\Shows\\Sunday.open-dmx.json" /></label></div>
            <div className="button-row"><button className="action-button" type="button" onClick={newProjectAction} disabled={busy}>NEW PROJECT</button><button className="action-button" type="button" onClick={loadProject} disabled={busy}>OPEN FROM PATH</button><button className="action-button start" type="button" onClick={saveProject} disabled={busy || !project}>SAVE PROJECT</button></div>
            <p className="subtle-copy">Project files are versioned JSON documents. Enter a full local path; the native Rust layer validates and writes atomically. Unsaved changes are protected when creating or opening another project.</p>
          </section>
          <section className="console-panel"><div className="panel-title"><div><span className="section-label">FIXTURE LIBRARY</span><h2>Profiles and modes</h2></div><span>{project?.fixture_profiles.length ?? 0} PROFILES</span></div>
            <div className="button-row"><label className="file-button">IMPORT GDTF<input type="file" accept=".gdtf,application/zip" disabled={busy} onChange={(e) => { void importGdtf(e.target.files?.[0]); e.currentTarget.value = ""; }} /></label><button className="small-button" type="button" onClick={() => setShowAdvanced((v) => !v)}>{showAdvanced ? "Hide details" : "Profile details"}</button></div>
            {project?.fixture_profiles.length ? <div className="profile-table"><table><thead><tr><th>MANUFACTURER</th><th>MODEL</th><th>MODES</th><th>SOURCE</th></tr></thead><tbody>{project.fixture_profiles.map((p) => <tr key={p.id} onClick={() => setProfileSelection(p.id)} className={profileSelection === p.id ? "selected-row" : ""}><td>{p.manufacturer}</td><td>{p.model}</td><td>{p.modes.length}</td><td>{p.source?.format ?? "Native"}</td></tr>)}</tbody></table></div> : <div className="empty-table">No fixture profiles yet. Import a GDTF file to add its supported fixture modes.</div>}
            {showAdvanced && project?.fixture_profiles.find((p) => p.id === profileSelection) && <pre className="json-inspector">{JSON.stringify(project.fixture_profiles.find((p) => p.id === profileSelection), null, 2)}</pre>}
          </section>
          <section className="console-panel"><div className="panel-title"><div><span className="section-label">PATCH</span><h2>Fixture patch</h2></div><div className="patch-view-tools"><span>{project?.patches.length ?? 0} FIXTURES</span><div role="group" aria-label="Fixture patch view"><button type="button" className={patchView === "table" ? "selected" : ""} aria-pressed={patchView === "table"} onClick={() => setPatchView("table")}>LIST</button><button type="button" className={patchView === "grid" ? "selected" : ""} aria-pressed={patchView === "grid"} onClick={() => setPatchView("grid")}>GRID</button></div></div></div>
            <div className="patch-form"><label>Profile<select value={profileSelection} onChange={(e) => { setProfileSelection(e.target.value); setModeSelection(""); }}><option value="">Select profile</option>{project?.fixture_profiles.map((p) => <option key={p.id} value={p.id}>{p.manufacturer} · {p.model}</option>)}</select></label><label>Mode<select value={modeSelection} onChange={(e) => setModeSelection(e.target.value)}><option value="">Select mode</option>{project?.fixture_profiles.find((p) => p.id === profileSelection)?.modes.map((m) => <option key={m.name} value={m.name}>{m.name} · {m.footprint} ch</option>)}</select></label><label>Universe<input type="number" min="1" value={patchUniverse} onChange={(e) => setPatchUniverse(e.target.value)} /></label><label>Start address<input type="number" min="1" max="512" value={patchAddress} onChange={(e) => setPatchAddress(e.target.value)} /></label><label>Count<input type="number" min="1" max="128" value={patchCount} onChange={(e) => setPatchCount(e.target.value)} /></label><button className="action-button start" type="button" onClick={addPatch} disabled={!project || busy}>PATCH FIXTURE(S)</button></div>
            {project?.patches.length ? (patchView === "table" ? <table><thead><tr><th>FIXTURE ID</th><th>PROFILE</th><th>MODE</th><th>UNIVERSE</th><th>ADDRESS</th><th>FOOTPRINT</th><th /></tr></thead><tbody>{project.patches.map((p) => { const profile = project.fixture_profiles.find((v) => v.id === p.profile_id); return <tr key={p.id} className={selectedPatch === p.id ? "selected-row" : ""} onClick={() => setSelectedPatch(p.id)}><td>{p.id.slice(0,8)}</td><td>{profile?.model ?? p.profile_id}</td><td>{p.mode_name}</td><td>U{getUniverse(p)}</td><td>{p.address.start}</td><td>{p.address.footprint}</td><td><button className="text-button danger" type="button" onClick={(e) => { e.stopPropagation(); removePatch(p.id); }}>Remove</button></td></tr>; })}</tbody></table> : <div className="patch-fixture-grid">{project.patches.map((p,index) => { const profile = project.fixture_profiles.find((v) => v.id === p.profile_id); return <div key={p.id} className={selectedPatch === p.id ? "patch-fixture-card selected" : "patch-fixture-card"}><button type="button" className="patch-fixture-select" onClick={() => setSelectedPatch(p.id)}><span>FIXTURE {String(index+1).padStart(2,"0")}</span><strong>{profile?.model ?? p.profile_id}</strong><small>{profile?.manufacturer ?? "Unknown manufacturer"} · {p.mode_name}</small><small>U{p.universe} / DMX {p.address.start}–{p.address.start+p.address.footprint-1}</small></button><button className="text-button danger" type="button" onClick={() => removePatch(p.id)}>REMOVE</button></div>; })}</div>) : <div className="empty-table">No fixtures patched. Choose a profile and mode, then assign a universe and starting address.</div>}
            <div className="universe-map-panel">
              <div className="universe-map-heading"><div><strong>DMX UNIVERSE MAP</strong><span>512 CHANNELS · FIXTURE FOOTPRINTS</span></div><label>VIEW UNIVERSE<select value={patchUniverse} onChange={(e) => setPatchUniverse(e.target.value)}>{Array.from(new Set(["1", ...(project?.patches.map((p) => String(p.universe)) ?? [])])).sort((x,y)=>Number(x)-Number(y)).map((u)=><option key={u} value={u}>Universe {u}</option>)}</select></label></div>
              <div className="universe-channel-grid" aria-label="512 channel patch map">{Array.from({length:512},(_,index)=>{const channel=index+1;const patch=project?.patches.find((p)=>p.universe===Number(patchUniverse)&&channel>=p.address.start&&channel<p.address.start+p.address.footprint);const profile=patch?project?.fixture_profiles.find((p)=>p.id===patch.profile_id):undefined;const active=patch?.id===selectedPatch;return <button key={channel} type="button" className={patch?"patched-channel"+(active?" selected":""):"empty-channel"} title={patch?profile?.model+" · "+patch.mode_name+" · DMX "+channel:"DMX "+channel+" · unpatched"} aria-label={patch?profile?.model+" channel "+channel:"Unpatched channel "+channel} onClick={()=>{if(patch)setSelectedPatch(patch.id);else setPatchAddress(String(channel));}}>{channel%16===1?<small>{channel}</small>:null}{patch&&channel===patch.address.start?<b>{profile?.model??"FIXTURE"}</b>:null}</button>;})}</div>
              <div className="universe-map-legend"><span><i className="legend-patched"/> PATCHED FOOTPRINT</span><span><i className="legend-selected"/> SELECTED FIXTURE</span><span><i className="legend-empty"/> AVAILABLE CHANNEL</span></div>
            </div>
            <div className="fixture-stage-panel">
              <div className="universe-map-heading"><div><strong>2D FIXTURE LAYOUT</strong><span>DRAG FIXTURES TO POSITION · SAVED IN PROJECT</span></div><div className="stage-tools"><span className="stage-front-label">FRONT OF STAGE</span><button className={snapStage ? "small-button selected" : "small-button"} type="button" aria-pressed={snapStage} onClick={() => setSnapStage((value) => !value)}>SNAP {snapStage ? "ON" : "OFF"}</button><span className="stage-selection-count">{stageSelection.filter((id) => project?.patches.some((patch) => patch.id === id && patch.universe === Number(patchUniverse))).length} SELECTED</span><button className="small-button" type="button" onClick={() => setStageSelection(selectAll((project?.patches.filter((p) => p.universe === Number(patchUniverse)) ?? []).map((p) => p.id)))}>SELECT ALL</button><button className="small-button" type="button" onClick={() => setStageSelection(invertSelection((project?.patches.filter((p) => p.universe === Number(patchUniverse)) ?? []).map((p) => p.id), stageSelection))}>INVERT</button><button className="small-button" type="button" onClick={() => setStageSelection(selectEveryNth((project?.patches.filter((p) => p.universe === Number(patchUniverse)) ?? []).map((p) => p.id), 2))}>EVERY 2ND</button><button className="small-button" type="button" onClick={() => setStageSelection([])}>CLEAR</button><button className="small-button" type="button" disabled={stageSelection.length < 2} onClick={() => alignStageSelection("left")}>ALIGN LEFT</button><button className="small-button" type="button" disabled={stageSelection.length < 2} onClick={() => alignStageSelection("center")}>ALIGN CENTER</button><button className="small-button" type="button" disabled={stageSelection.length < 2} onClick={() => alignStageSelection("top")}>ALIGN TOP</button><button className="small-button" type="button" disabled={stageSelection.length < 2} onClick={() => alignStageSelection("middle")}>ALIGN MIDDLE</button><button className="small-button" type="button" disabled={stageSelection.length < 3} onClick={() => alignStageSelection("distribute")}>DISTRIBUTE X</button><button className="small-button" type="button" disabled={stageSelection.length < 3} onClick={() => alignStageSelection("distribute-y")}>DISTRIBUTE Y</button><button className="small-button" type="button" disabled={!selectedPatch || !project?.patches.some((p) => p.id === selectedPatch && p.universe === Number(patchUniverse))} onClick={rotateSelectedFixture}>ROTATE SELECTED 45</button><label className="stage-zoom">ZOOM <input type="range" min="50" max="150" step="5" value={stageZoom} onChange={(event) => setStageZoom(Number(event.target.value))}/><span>{stageZoom}%</span></label></div></div>
              <div className="fixture-stage-canvas" style={{ transform: "scale(" + (stageZoom / 100) + ")", transformOrigin: "top left", width: (10000 / stageZoom) + "%" }} onDragOver={(event) => event.preventDefault()} onDrop={dropFixtureOnStage}><div className="fixture-stage-grid"/><div className="fixture-stage-frontline"/>
                {(project?.patches.filter((p)=>p.universe===Number(patchUniverse))??[]).map((p,index)=>{const profile=project?.fixture_profiles.find((v)=>v.id===p.profile_id);const active=p.id===selectedPatch;const saved=project?.fixture_layout.find((item)=>item.patch_id===p.id);const count=project?.patches.filter((item)=>item.universe===Number(patchUniverse)).length??1;const x=saved?.x??Math.round((((index%6)+0.5)/6)*10_000);const y=saved?.y??Math.round(((Math.floor(index/6)+0.5)/Math.max(1,Math.ceil(count/6)))*10_000);return <button key={p.id} type="button" draggable className={"stage-fixture"+(active?" selected":"")} style={{left:(x/100)+"%",top:(y/100)+"%",transform:"translate(-50%,-50%) rotate("+ (saved?.rotation_degrees??0) +"deg)"}} onDragStart={(event)=>event.dataTransfer.setData("application/x-open-dmx-fixture",p.id)} onClick={(event)=>{setSelectedPatch(p.id);setStageSelection((current)=>event.shiftKey?(current.includes(p.id)?current.filter((id)=>id!==p.id):[...current,p.id]):[p.id]);}} title="Drag to reposition; click to select; Shift-click to multi-select"><i>✦</i><b>{profile?.model??"Fixture"}</b><small>U{p.universe} · {p.address.start}</small></button>;})}
                {!project?.patches.some((p)=>p.universe===Number(patchUniverse))&&<span className="stage-empty">Patch fixtures in this universe to arrange them here.</span>}
              </div>
              <div className="stage-preview-note">Positions and rotation are saved with the project. Drag a fixture to move it; select it and use Rotate to adjust its orientation. Fixtures without saved positions use a patch-order starting layout.</div>
            </div>
            <div className="subtle-copy">The project validator rejects overlapping footprints, missing profile references, invalid addresses and mode/footprint mismatches before saving.</div>
          </section>
          <section className="console-panel"><div className="panel-title"><div><span className="section-label">FIXTURE GROUPS</span><h2>Selection sets</h2></div><span>{project?.fixture_groups.length ?? 0} GROUPS</span></div>
            <div className="group-create-row"><label>Group name<input value={groupName} onChange={(e) => setGroupName(e.target.value)} /></label><span>{groupMembers.length} fixtures selected</span><button className="action-button start" type="button" disabled={!project || !groupMembers.length} onClick={createFixtureGroup}>CREATE GROUP</button></div>
            <div className="group-member-picker">{project?.patches.map((p) => { const profile = project.fixture_profiles.find((v) => v.id === p.profile_id); return <label key={p.id}><input type="checkbox" checked={groupMembers.includes(p.id)} onChange={(e) => setGroupMembers((old) => e.target.checked ? [...old, p.id] : old.filter((id) => id !== p.id))} /><span>{profile?.model ?? "Fixture"} · U{getUniverse(p)} / {p.address.start}</span></label>; })}</div>
            {project?.fixture_groups.length ? <div className="fixture-groups-list">{project.fixture_groups.map((g) => <div className="fixture-group-row" key={g.id}><div><strong>{g.name}</strong><span>{g.patch_ids.length} fixtures</span></div><div className="group-edit-members">{project.patches.map((p) => { const profile = project.fixture_profiles.find((v) => v.id === p.profile_id); return <label key={p.id} title={profile?.model ?? p.id}><input type="checkbox" checked={g.patch_ids.includes(p.id)} onChange={(e) => updateGroupMembers(g.id, p.id, e.target.checked)} /><span>{profile?.model ?? p.id.slice(0,8)}</span></label>; })}</div><button className="text-button danger" type="button" onClick={() => removeFixtureGroup(g.id)}>Delete</button></div>)}</div> : <div className="empty-table">No groups yet. Select patched fixtures above and create a selection set.</div>}
          </section>
          <section className="console-panel"><div className="panel-title"><div><span className="section-label">HARDWARE INVENTORY</span><h2>Network and USB devices</h2></div><button className="small-button" type="button" onClick={refreshHardware} disabled={busy}>SCAN LOCAL DEVICES</button></div>
            <div className="hardware-grid"><div><h3>Network interfaces</h3><select value={selectedInterface} onChange={(e) => setSelectedInterface(e.target.value)}><option value="">Select IPv4 interface</option>{interfaces.flatMap((n) => n.ipv4Addresses.map((a) => <option key={n.name+a.ip} value={a.ip}>{n.name} · {a.ip}{n.isUp ? "" : " (down)"}</option>))}</select><button className="small-button" type="button" onClick={discoverArtNet} disabled={busy || !selectedInterface}>DISCOVER ART-NET NODES</button>{nodes.map((n) => <div className="device-row" key={n.ip}><strong>{n.ip}</strong><span>{n.long_name ?? n.short_name ?? "Art-Net node"}</span></div>)}</div><div><h3>Serial ports</h3>{ports.length ? ports.map((p) => <div className="device-row" key={p.portName}><strong>{p.portName}</strong><span>{p.portType}</span></div>) : <p className="subtle-copy">Scan to enumerate available serial devices.</p>}</div></div>
          </section>
        </div>}

        {page === "control" && <div className="control-workspace">
          <div className="control-mode-tabs" role="tablist" aria-label="Control surface"><button type="button" role="tab" aria-selected={controlMode === "fixtures"} className={controlMode === "fixtures" ? "selected" : ""} onClick={() => setControlMode("fixtures")}>FIXTURE PROGRAMMER</button><button type="button" role="tab" aria-selected={controlMode === "manual"} className={controlMode === "manual" ? "selected" : ""} onClick={() => setControlMode("manual")}>MANUAL DMX</button></div>
          <section className="console-panel effect-library-panel">
            <div className="panel-title"><div><span className="section-label">PROCEDURAL CONTROL</span><h2>Value &amp; Curve effects</h2></div><span>{project?.effects.length ?? 0} SAVED EFFECTS</span></div>
            <div className="scene-toolbar effect-toolbar">
              <label>Effect name<input value={effectName} onChange={(e) => setEffectName(e.target.value)} /></label>
              <label>Effect type<select value={effectKind} onChange={(e) => setEffectKind(e.target.value as EffectDefinition["kind"])}><option value="value">Value</option><option value="curve">Curve</option></select></label>
              <label>Attribute<select value={effectAttribute || selectedMode?.channels.flatMap((channel) => channel.logical_channels.map((logical) => logical.attribute)).find((item) => item.trim()) || ""} onChange={(e) => setEffectAttribute(e.target.value)}>{Array.from(new Set(selectedMode?.channels.flatMap((channel) => channel.logical_channels.map((logical) => logical.attribute)) ?? [])).map((attribute) => <option key={attribute} value={attribute}>{attribute}</option>)}</select></label>
              <label>Waveform<select value={effectWaveform} onChange={(e) => setEffectWaveform(e.target.value as EffectDefinition["waveform"])}><option value="sine">Sine</option><option value="triangle">Triangle</option><option value="square">Square</option><option value="sawtooth_forward">Saw forward</option><option value="sawtooth_reverse">Saw reverse</option></select></label>
              <label>Rate · Hz<input type="number" min="0" max="20" step="0.1" value={effectRate} onChange={(e) => setEffectRate(Number(e.target.value) || 0)} /></label>
              <label>Size<input type="number" min="0" max="1" step="0.05" value={effectSize} onChange={(e) => setEffectSize(Number(e.target.value) || 0)} /></label>
              <label>Fixture phase spread<input type="number" min="-4" max="4" step="0.125" value={effectSpread} onChange={(e) => setEffectSpread(Number(e.target.value) || 0)} /></label>
              <button className="action-button" type="button" disabled={!selectedPatchData || !selectedMode} onClick={createValueEffect}>SAVE EFFECT FOR SELECTED FIXTURE</button>
            </div>
            <div className="output-controls effect-transport"><button className="action-button start" type="button" onClick={startEffectPlayback} disabled={busy || effectPlaying || !output.running || outputFaulted}>START LIVE EFFECTS</button><button className="action-button stop" type="button" onClick={stopEffectPlayback} disabled={!effectPlaying}>STOP EFFECTS</button><span className="subtle-copy">{effectPlaying ? "LIVE · 25 FPS TARGET" : "STOPPED · EXPLICIT START REQUIRED"}</span></div>
            {project?.effects.length ? <div className="scene-list">{project.effects.map((effect) => <div className="scene-row" key={effect.id}><div><strong>{effect.name}</strong><span>{effect.kind.toUpperCase()} · {effect.attribute} · {effect.waveform.replaceAll("_"," ")} · {effect.rate_hz.toFixed(2)} Hz · {effect.target_patch_ids.length} fixture(s)</span><span className="subtle-copy">{effect.enabled ? "Enabled definition · applied when live playback starts." : "Disabled definition · no live contribution."}</span></div><button type="button" className="small-button" onClick={() => toggleEffect(effect.id)}>{effect.enabled ? "DISABLE" : "ENABLE"}</button><button type="button" className="text-button danger" onClick={() => deleteEffect(effect.id)}>Delete</button></div>)}</div> : <p className="subtle-copy">Save procedural effects, enable the definitions you want, then explicitly start live playback.</p>}
          </section>
          <section className="console-panel scene-snapshot-panel"><div className="panel-title"><div><span className="section-label">SCENE LIBRARY</span><h2>Scene banks</h2></div><span>{project?.scenes.length ?? 0} SAVED SCENES · {project?.scene_banks.length ?? 0} BANKS</span></div>
            <div className="scene-toolbar"><label>Bank name<input value={sceneBankName} onChange={(e) => setSceneBankName(e.target.value)} /></label><button className="small-button" type="button" disabled={!project} onClick={createSceneBank}>CREATE BANK</button><label>Active bank<select value={selectedSceneBank} onChange={(e) => setSelectedSceneBank(e.target.value)}><option value="">All / unassigned</option>{project?.scene_banks.map((bank) => <option key={bank.id} value={bank.id}>{bank.name}</option>)}</select></label><label>Scene name<input value={sceneName} onChange={(e) => setSceneName(e.target.value)} /></label><button className="action-button" type="button" disabled={!project || !project.patches.length || busy} onClick={captureScene}>CAPTURE CURRENT PROGRAMMER</button><label>Recall scene<select value={selectedScene} onChange={(e) => recallScene(e.target.value)}><option value="">Choose scene</option>{project?.scenes.filter((scene) => !selectedSceneBank || project.scene_banks.find((bank) => bank.id === selectedSceneBank)?.scene_ids.includes(scene.id)).map((scene) => <option key={scene.id} value={scene.id}>{scene.name}</option>)}</select></label></div>
            {project?.scene_banks.length ? <div className="scene-bank-list">{project.scene_banks.map((bank) => <div className="scene-bank-row" key={bank.id}><strong>{bank.name}</strong><span>{bank.scene_ids.length} scenes</span><button className="text-button danger" type="button" onClick={() => deleteSceneBank(bank.id)}>Delete bank</button></div>)}</div> : <p className="subtle-copy">Create banks to organize saved looks. Existing projects without banks remain compatible; their scenes appear as unassigned.</p>}
            {project?.scenes.length ? <div className="scene-list">{project.scenes.filter((scene) => !selectedSceneBank || project.scene_banks.find((bank) => bank.id === selectedSceneBank)?.scene_ids.includes(scene.id)).map((scene) => <div className={selectedScene === scene.id ? "scene-row selected" : "scene-row"} key={scene.id}><button type="button" onClick={() => recallScene(scene.id)}><strong>{scene.name}</strong><span>{scene.values.length} active channel contributions · recall only, no transmission</span></button><label>Bank<select aria-label={"Bank for " + scene.name} value={project.scene_banks.find((bank) => bank.scene_ids.includes(scene.id))?.id ?? ""} onChange={(e) => assignSceneToBank(scene.id,e.target.value)}><option value="">Unassigned</option>{project.scene_banks.map((bank) => <option key={bank.id} value={bank.id}>{bank.name}</option>)}</select></label><button type="button" className="text-button danger" onClick={() => deleteScene(scene.id)}>Delete</button></div>)}</div> : <p className="subtle-copy">Capture stores active programmer contributions. Recalling loads a look into the programmer only; it never transmits by itself.</p>}
          </section>
          <section hidden={controlMode !== "fixtures"} className="console-panel"><div className="panel-title"><div><span className="section-label">PROGRAMMER</span><h1>Fixture control</h1></div><span>{project?.patches.length ?? 0} PATCHED FIXTURES</span></div>
            {!project?.patches.length ? <div className="empty-table">Open Setup and import a fixture profile, then patch a fixture to start programming.</div> : <div className="control-layout"><aside className="fixture-list"><h3>FIXTURE LIST</h3><select className="fixture-group-filter" value={selectedGroup} onChange={(e) => { setSelectedGroup(e.target.value); const group = project.fixture_groups.find((g) => g.id === e.target.value); if (group?.patch_ids.length) setSelectedPatch(group.patch_ids[0]); }}><option value="">All fixtures</option>{project.fixture_groups.map((g) => <option key={g.id} value={g.id}>{g.name}</option>)}</select>{project.patches.filter((p) => !selectedGroup || project.fixture_groups.find((g) => g.id === selectedGroup)?.patch_ids.includes(p.id)).map((p) => { const profile = project.fixture_profiles.find((v) => v.id === p.profile_id); return <button type="button" key={p.id} className={selectedPatch === p.id ? "fixture-entry selected" : "fixture-entry"} onClick={() => setSelectedPatch(p.id)}><strong>{profile?.model ?? p.profile_id}</strong><span>U{getUniverse(p)} · {p.address.start}</span></button>; })}</aside><div className="programmer-area">{selectedPatchData && selectedMode ? <><div className="programmer-heading"><div><span className="section-label">{selectedProfile?.manufacturer}</span><h2>{selectedProfile?.model} · {selectedMode.name}</h2></div><span>{selectedMode.footprint} CHANNEL FOOTPRINT</span></div><div className="programmer-feature-tabs" role="group" aria-label="Programmer feature filter">{(["ALL","DIMMER","COLOR","POSITION","GOBO","BEAM","FOCUS","OTHER"] as FeatureTab[]).map((feature) => <button key={feature} type="button" className={selectedFeature === feature ? "selected" : ""} aria-pressed={selectedFeature === feature} onClick={() => setSelectedFeature(feature)}>{feature}</button>)}</div><div className="channel-grid">{selectedMode.channels.map((channel,index)=>({channel,index})).filter(({channel})=>selectedFeature === "ALL" || channelFeature(channel) === selectedFeature).map(({channel,index}) => { const max = channel.resolution === "sixteen_bit" ? 65535 : 255; const selectionKey = `${selectedPatchData.id}:${index}`; const logicalIndex = selectedLogicalChannels[selectionKey] ?? 0; const key = `${selectionKey}:${logicalIndex}`; const logical = channel.logical_channels[logicalIndex]; const value = controlValues[key] ?? logical?.default_value ?? 0; return <div className="channel-control" key={channel.name+index}><div className="channel-top"><strong>{channel.name}</strong><button className={activeControls[selectionKey] ? "channel-enable active" : "channel-enable"} type="button" aria-pressed={!!activeControls[selectionKey]} onClick={() => setActiveControls((v) => ({ ...v, [selectionKey]: !v[selectionKey] }))}>{activeControls[selectionKey] ? "ON" : "OFF"}</button><span>{channel.resolution === "sixteen_bit" ? "16-BIT" : "8-BIT"}</span></div>{channel.logical_channels.length > 1 && <select className="logical-channel-select" aria-label={`${channel.name} attribute`} value={logicalIndex} onChange={(e) => setSelectedLogicalChannels((old) => ({ ...old, [selectionKey]: Number(e.target.value) }))}>{channel.logical_channels.map((item, logicalPosition) => <option key={item.attribute+logicalPosition} value={logicalPosition}>{item.attribute}</option>)}</select>}<input aria-label={logical?.attribute ?? channel.name} type="range" min="0" max={max} value={value} onChange={(e) => { setControlValues((v) => ({ ...v, [key]: Number(e.target.value) })); setActiveControls((v) => ({ ...v, [selectionKey]: true })); }} /><div className="channel-bottom"><span>{logical?.attribute ?? "Channel"}</span><input aria-label={`${logical?.attribute ?? channel.name} value`} type="number" min="0" max={max} value={value} onChange={(e) => { setControlValues((v) => ({ ...v, [key]: Math.max(0, Math.min(max, Number(e.target.value) || 0)) })); setActiveControls((v) => ({ ...v, [selectionKey]: true })); }} /></div><div className="channel-offset">DMX {channel.offsets.map((o) => selectedPatchData.address.start + o).join(" / ")}</div></div>; })}</div><div className="button-row programmer-actions"><button className="action-button" type="button" onClick={() => renderPreview(false)} disabled={busy}>RENDER OFFLINE PREVIEW</button><button className="action-button start" type="button" onClick={() => renderPreview(true)} disabled={busy || !output.running}>RENDER &amp; SUBMIT LIVE</button>{selectedGroup && (project.fixture_groups.find((group) => group.id === selectedGroup)?.patch_ids.length ?? 0) > 1 && <button className="small-button" type="button" onClick={applySelectedLookToGroup} disabled={busy}>APPLY LOOK TO GROUP</button>}<button className="small-button" type="button" onClick={() => { setControlValues({}); setActiveControls({}); setPreview([]); }}>RESET CONTROLS</button><span className="programmer-semantics">OFF = no contribution · 0 = active DMX zero</span></div>{preview.length > 0 && <div className="preview-output"><strong>OFFLINE PREVIEW · NO TRANSMISSION</strong>{preview.map((f) => <div key={f.universe}>U{f.universe}: {f.slots.slice(0,24).map((v) => v.toString().padStart(3,"0")).join(" ")}</div>)}</div>}</> : <div className="empty-table">Select a fixture from the list to expose its profile-driven controls.</div>}</div></div>}
          </section>
          <section hidden={controlMode !== "manual"} className="console-panel">
            <div className="panel-title"><div><span className="section-label">DIRECT CHANNEL CONTROL</span><h1>Manual DMX</h1></div><span>512 SLOTS · 8-BIT</span></div>
            <div className="manual-toolbar"><label>Application universe<input type="number" min="1" value={manualUniverse} onChange={(e) => setManualUniverse(e.target.value)} /></label><label>Channel bank<select value={manualPage} onChange={(e) => setManualPage(Number(e.target.value))}>{Array.from({length:16},(_,i)=><option key={i} value={i}>Channels {i*32+1}–{i*32+32}</option>)}</select></label><button className="small-button" type="button" onClick={() => setManualSlots(Array(512).fill(0))}>CLEAR ALL VALUES</button></div>
            <div className="manual-channel-grid">{manualSlots.slice(manualPage*32,manualPage*32+32).map((value,index)=>{const channel=manualPage*32+index+1;return <div className="manual-channel" key={channel}><div><strong>{String(channel).padStart(3,"0")}</strong><span>{value.toString().padStart(3,"0")}</span></div><input aria-label={"DMX channel "+channel} type="range" min="0" max="255" value={value} onChange={(e)=>setManualSlots((old)=>old.map((v,i)=>i===channel-1?Number(e.target.value):v))}/><input aria-label={"DMX channel "+channel+" numeric value"} type="number" min="0" max="255" value={value} onChange={(e)=>setManualSlots((old)=>old.map((v,i)=>i===channel-1?Math.max(0,Math.min(255,Number(e.target.value)||0)):v))}/></div>})}</div>
            <div className="manual-footer"><span>Editing U{manualUniverse} · channels {manualPage*32+1}–{manualPage*32+32}. Values remain local until submitted.</span><div className="manual-paging"><button className="small-button" type="button" disabled={manualPage===0} onClick={()=>setManualPage((v)=>Math.max(0,v-1))}>PREVIOUS</button><span>{manualPage+1} / 16</span><button className="small-button" type="button" disabled={manualPage===15} onClick={()=>setManualPage((v)=>Math.min(15,v+1))}>NEXT</button></div></div>
            <div className="warning-row"><strong>FULL FRAME</strong><span>Submitting this manual surface sends all 512 slot values for the selected universe. It can overwrite fixture-programmer values in that universe.</span></div>
            <label className="confirm-row"><input type="checkbox" checked={manualArmed} disabled={busy || !output.running} onChange={(e)=>setManualArmed(e.target.checked)}/><span>I understand this submits the complete 512-slot frame to the active output.</span></label>
            <div className="button-row"><button className="action-button start" type="button" disabled={busy || !output.running || !manualArmed} onClick={submitManualFrame}>SUBMIT FULL FRAME</button><button className="action-button" type="button" onClick={()=>setManualSlots(Array(512).fill(0))}>ZERO ALL CHANNELS</button></div>
          </section>
        </div>}

        {page === "show" && <div className="setup-workspace">
          <section className="console-panel"><div className="panel-title"><div><span className="section-label">SHOW SEQUENCE</span><h1>Show Builder</h1></div><span>{project?.show_cues.length ?? 0} CUES</span></div>
            {!project ? <div className="empty-table">Create or open a project in Setup before building a show.</div> : <>
              <div className="scene-toolbar"><button className="small-button" type="button" onClick={createShowTrack}>ADD TIMELINE TRACK</button><label>Cue name<input value={cueName} onChange={(e) => setCueName(e.target.value)} /></label><label>Source scene<select value={cueScene} onChange={(e) => setCueScene(e.target.value)}><option value="">Select saved scene</option>{project.scenes.map((scene) => <option key={scene.id} value={scene.id}>{scene.name}</option>)}</select></label><button className="action-button start" type="button" disabled={!project.scenes.length} onClick={addShowCue}>ADD CUE TO SHOW</button></div>
              {project.show_tracks.length ? <div className="super-scene-timeline"><div className="timeline-lanes-heading"><strong>SUPER SCENES · MULTITRACK</strong><span>Clips are persisted independently of the sequential cue list.</span></div>{project.show_tracks.map((track) => <div className="timeline-track" key={track.id}><div className="timeline-track-name"><strong>{track.name}</strong><span>{track.clips.length} clips</span></div><div className="timeline-track-lane">{track.clips.length ? track.clips.map((clip) => <div className="timeline-clip" key={clip.id} style={{ left: `${clip.start_ms / Math.max(10000, ...project.show_tracks.flatMap((item) => item.clips.map((part) => part.start_ms + part.duration_ms))) * 100}%`, width: `${Math.max(3, clip.duration_ms / Math.max(10000, ...project.show_tracks.flatMap((item) => item.clips.map((part) => part.start_ms + part.duration_ms))) * 100)}%` }}><strong>{project.scenes.find((scene) => scene.id === clip.scene_id)?.name ?? "Missing scene"}</strong><button type="button" aria-label="Remove timeline clip" onClick={() => removeTimelineClip(track.id, clip.id)}>×</button></div>) : <span className="timeline-empty">Add a cue below to populate this track.</span>}</div><div className="timeline-track-actions"><select aria-label={`Add cue to ${track.name}`} defaultValue="" onChange={(event) => { if (event.target.value) addCueToTimelineTrack(track.id, event.target.value); event.target.value = ""; }}><option value="">ADD CUE…</option>{project.show_cues.map((cue) => <option key={cue.id} value={cue.id}>{cue.name}</option>)}</select></div></div>)}</div> : <div className="empty-table">Add timeline tracks to build independent Super Scenes lanes.</div>}{project.show_cues.length ? <div className="show-timeline"><div className="timeline-ruler"><span>SEQUENCE</span><span>SCENE / TIMING</span><span>TRANSITION</span><span>ORDER</span></div>{project.show_cues.map((cue,index) => { const scene = project.scenes.find((item) => item.id === cue.scene_id); return <div className="show-cue-row" key={cue.id}><div className="cue-index">{String(index+1).padStart(2,"0")}</div><div className="cue-details"><input aria-label="Cue name" value={cue.name} onChange={(e) => updateShowCue(cue.id,{name:e.target.value})}/><span>{scene?.name ?? "Missing scene"}</span></div><label>Duration (ms)<input type="number" min="1" value={cue.duration_ms} onChange={(e) => updateShowCue(cue.id,{duration_ms:Math.max(1,Number(e.target.value)||1),fade_ms:Math.min(cue.fade_ms,Math.max(1,Number(e.target.value)||1))})}/></label><label>Fade (ms)<input type="number" min="0" max={cue.duration_ms} value={cue.fade_ms} onChange={(e) => updateShowCue(cue.id,{fade_ms:Math.max(0,Math.min(cue.duration_ms,Number(e.target.value)||0))})}/></label><div className="cue-order"><button className="small-button" type="button" disabled={index===0} onClick={()=>moveShowCue(cue.id,-1)}>↑</button><button className="small-button" type="button" disabled={index===project.show_cues.length-1} onClick={()=>moveShowCue(cue.id,1)}>↓</button><button className="text-button danger" type="button" onClick={()=>deleteShowCue(cue.id)}>Remove</button></div></div>; })}</div> : <div className="empty-table">No cues yet. Capture scenes in Control, then add them to this sequence.</div>}
              <div className="show-playback-controls"><label className="confirm-row"><input type="checkbox" checked={showPlaybackArmed} disabled={!output.running || outputFaulted || showPlaying} onChange={(e) => { if (e.target.checked && !window.confirm("Arm live show playback? Pressing PLAY will transmit the cue sequence to the active output.")) return; setShowPlaybackArmed(e.target.checked); }} /><span>ARM LIVE SHOW PLAYBACK — {showPlaybackArmed ? "ARMED" : "DISARMED"}</span></label><button className="action-button start" type="button" disabled={!showPlaybackArmed || !output.running || outputFaulted || showPlaying || !project.show_cues.length} onClick={() => void playShowSequence()}>PLAY SHOW</button><button className="action-button stop" type="button" disabled={!showPlaying} onClick={stopShowSequence}>STOP PLAYBACK</button><span>{showPlaying ? "PLAYING · LIVE DMX" : "STOPPED · EDITOR READY"}</span></div>
              <div className="show-builder-notice"><strong>LIVE PLAYBACK · OPERATOR ARMED</strong><span>Each cue submits interpolated fixture controls during its fade, then holds for the remaining cue duration. Playback requires a healthy active output and a second confirmation. Stopping playback leaves the last submitted look on the output; it does not promise a blackout.</span></div>
            </>}
          </section>
        </div>}
        {page === "touch" && <div className="setup-workspace touch-workspace">
          <section className="console-panel"><div className="panel-title"><div><span className="section-label">LOCAL OPERATOR SURFACE</span><h1>Touch</h1></div><span>LOCAL ONLY · NO REMOTE SERVER</span></div>
            {!project ? <div className="empty-table">Create or open a project, then save scenes in Control to build Touch pages.</div> : <>
              <div className="touch-page-toolbar"><label>New page<input value={touchPageName} onChange={(e) => setTouchPageName(e.target.value)} /></label><button className="action-button" type="button" onClick={createTouchPage}>CREATE PAGE</button><label>Active page<select value={selectedTouchPage} onChange={(e) => setSelectedTouchPage(e.target.value)}><option value="">Select page</option>{project.touch_pages.map((item) => <option key={item.id} value={item.id}>{item.name}</option>)}</select></label><label>Add scene<select value={touchScene} onChange={(e) => setTouchScene(e.target.value)}><option value="">Select scene</option>{project.scenes.map((item) => <option key={item.id} value={item.id}>{item.name}</option>)}</select></label><button className="small-button" type="button" disabled={!selectedTouchPage || !touchScene} onClick={addTouchButton}>ADD BUTTON</button></div>
              <label className="touch-live-toggle"><input type="checkbox" checked={touchLiveArmed} disabled={!output.running && !touchLiveArmed} onChange={(e) => { if (e.target.checked && !window.confirm("Enable live Touch triggers? Pressing a Touch tile will immediately submit its full fixture scene to the active DMX output.")) return; setTouchLiveArmed(e.target.checked); }} /><span>LIVE TRIGGERS — {touchLiveArmed ? "ARMED" : "DISARMED"}</span><small>{touchLiveArmed ? "Touch tiles transmit immediately to the active output." : "Tiles only load scene values into the programmer. No DMX is sent."}</small></label>
              {project.touch_pages.length ? project.touch_pages.filter((item) => !selectedTouchPage || item.id === selectedTouchPage).map((touchPage) => <div className="touch-page" key={touchPage.id}><div className="touch-page-heading"><h2>{touchPage.name}</h2><button className="text-button danger" type="button" onClick={() => deleteTouchPage(touchPage.id)}>DELETE PAGE</button></div>{touchPage.buttons.length ? <div className="touch-button-grid">{touchPage.buttons.map((button) => <div className="touch-button-cell" key={button.id}><button className="touch-trigger" type="button" onClick={() => triggerTouchScene(button.scene_id)}>{button.label}</button><button className="text-button danger" type="button" onClick={() => removeTouchButton(button.id)}>Remove</button></div>)}</div> : <div className="empty-table">This page has no buttons. Add saved scenes using the toolbar above.</div>}</div>) : <div className="empty-table">No Touch pages yet. Create a page and add scene buttons.</div>}
            </>}
          </section>
        </div>}
        <footer className="status-bar"><span><i className={runtime.coreReady ? "lamp ready" : "lamp"} />{runtime.coreReady ? "NATIVE CORE CONNECTED" : "NATIVE CORE NOT READY"}</span><span>{project ? `${project.fixture_profiles.length} PROFILES · ${project.patches.length} PATCHES` : "NO PROJECT"}</span><span>{output.running ? `OUTPUT ACTIVE · ${output.backend.toUpperCase()}` : "OUTPUT INACTIVE"}</span></footer>
      </main>
    </div>
  </div>;
}
