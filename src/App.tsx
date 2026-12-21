import { useMemo, useState, type CSSProperties } from "react";

type Workspace = "setup" | "control" | "touch";
type Feature = "DIMMER" | "COLOR" | "POSITION" | "GOBO" | "BEAM" | "FOCUS" | "OTHER" | "FADERS";
type Fixture = { id:number; name:string; kind:string; address:number; channels:number; color:string; x:number; y:number; selected:boolean };
type Scene = { id:number; name:string; type:string; color:string; playing:boolean };

const initialFixtures: Fixture[] = [
  {id:1,name:"LED PAR 1",kind:"RGBW PAR",address:1,channels:8,color:"#d8b44b",x:12,y:22,selected:true},
  {id:2,name:"LED PAR 2",kind:"RGBW PAR",address:9,channels:8,color:"#d8b44b",x:29,y:22,selected:true},
  {id:3,name:"LED PAR 3",kind:"RGBW PAR",address:17,channels:8,color:"#d8b44b",x:46,y:22,selected:true},
  {id:4,name:"LED PAR 4",kind:"RGBW PAR",address:25,channels:8,color:"#d8b44b",x:63,y:22,selected:true},
  {id:5,name:"MOVING HEAD 1",kind:"BEAM 150",address:33,channels:16,color:"#6c9ebd",x:18,y:69,selected:false},
  {id:6,name:"MOVING HEAD 2",kind:"BEAM 150",address:49,channels:16,color:"#6c9ebd",x:39,y:69,selected:false},
  {id:7,name:"MOVING HEAD 3",kind:"BEAM 150",address:65,channels:16,color:"#6c9ebd",x:60,y:69,selected:false},
  {id:8,name:"MOVING HEAD 4",kind:"BEAM 150",address:81,channels:16,color:"#6c9ebd",x:81,y:69,selected:false},
];
const initialScenes: Scene[] = [
  {id:1,name:"Warm Wash",type:"STATIC",color:"#c38d45",playing:true},
  {id:2,name:"Cool Wash",type:"STATIC",color:"#5b91bd",playing:false},
  {id:3,name:"Rainbow",type:"COLOUR FX",color:"#9c70bd",playing:false},
  {id:4,name:"Front Fan",type:"MOVE FX",color:"#4e9e91",playing:false},
  {id:5,name:"Slow Chase",type:"CHASER FX",color:"#c16b85",playing:false},
  {id:6,name:"Blinder",type:"STATIC",color:"#bd9b48",playing:false},
  {id:7,name:"Pulse",type:"VALUE FX",color:"#6b88ad",playing:false},
  {id:8,name:"Sunday Intro",type:"SUPER SCENE",color:"#a17b55",playing:false},
];
const features: Feature[] = ["DIMMER","COLOR","POSITION","GOBO","BEAM","FOCUS","OTHER","FADERS"];
const fixtureLibrary = ["LED PAR RGBW","Moving Head Beam 150","Moving Head Spot","LED Bar 12x RGB","Generic Dimmer","RGBW Matrix","RGB LED Strip","Profile Builder…"];

function Glyph({name}:{name:string}) {
  const paths:Record<string,string>={save:"M4 3h14l3 3v15H3V3z M7 3v6h10V3 M7 21v-8h10v8",open:"M3 7h7l2 2h9v11H3z M3 7V4h7l2 3",settings:"M12 8a4 4 0 1 0 0 8 4 4 0 0 0 0-8z M12 2v3m0 14v3M2 12h3m14 0h3M5 5l2 2m10 10 2 2m0-14-2 2M7 17l-2 2",play:"M7 4v16l13-8z",plus:"M12 5v14M5 12h14",grid:"M3 3h7v7H3z M14 3h7v7h-7z M3 14h7v7H3z M14 14h7v7h-7z",menu:"M3 6h18M3 12h18M3 18h18"};
  return <svg viewBox="0 0 24 24" aria-hidden="true"><path d={paths[name]||paths.grid}/></svg>;
}

function TopBar({workspace,setWorkspace}:{workspace:Workspace;setWorkspace:(w:Workspace)=>void}) {
  return <header className="topbar">
    <div className="brand"><div className="brand-mark">OD</div><div className="brand-word">OPEN DMX<span>LIGHTING CONTROL</span></div></div>
    <div className="top-divider"/>
    <div className="project"><span>PROJECT</span><strong>Sunday Service Show.dmx</strong><i>●</i></div>
    <div className="top-spacer"/>
    <div className="transport"><button title="Go / play">GO</button><span>BPM</span><strong>120</strong><span className="pulse-label">PULSE</span><i className="pulse-led"/></div>
    <div className="top-divider"/>
    <div className="top-icons"><button title="Save project"><Glyph name="save"/></button><button title="Open project"><Glyph name="open"/></button><button title="Settings"><Glyph name="settings"/></button></div>
    <div className="top-divider"/>
    <div className="output-chip"><i/>VIRTUAL OUTPUT</div>
    <div className="workspace-tabs">{(["setup","control","touch"] as Workspace[]).map(w=><button key={w} className={workspace===w?"active":""} onClick={()=>setWorkspace(w)}>{w.toUpperCase()}</button>)}</div>
  </header>;
}

function FixtureStage({fixtures,setFixtures,compact=false}:{fixtures:Fixture[];setFixtures:(f:Fixture[])=>void;compact?:boolean}) {
  return <div className={compact?"stage-view compact":"stage-view"}>
    <div className="stage-toolbar"><div className="toolset"><button className="tool-active">▧</button><button>⌁</button><button>✥</button><button>✋</button><span className="tool-sep"/><button>▦</button><button>⊞</button></div><div className="stage-zoom"><button>⊖</button><span/><button>⊕</button><button>FIT</button></div><span className="stage-caption">2D FIXTURE VIEW</span></div>
    <div className="stage-canvas"><div className="stage-grid"/>
      <div className="stage-label front">FRONT OF STAGE</div>
      {fixtures.map(f=><button key={f.id} className={"fixture-node "+(f.selected?"is-selected":"")} style={{left:f.x+"%",top:f.y+"%",borderColor:f.color}} onClick={()=>setFixtures(fixtures.map(x=>({...x,selected:x.id===f.id?!x.selected:x.selected})))} title={f.name+" · U1 / "+f.address}>
        <span className="fixture-glyph" style={{background:f.color}}>{f.kind.includes("BEAM")?"✦":"●"}</span><b>{f.id}</b><small>{f.name.replace("MOVING HEAD ","MH ").replace("LED PAR ","PAR ")}</small>
      </button>)}
    </div>
    <div className="stage-footer"><span>{fixtures.filter(f=>f.selected).length} FIXTURES SELECTED</span><span>GROUP: ALL FIXTURES</span><span>INDEX ORDER: PATCH</span></div>
  </div>;
}

function SetupWorkspace({fixtures,setFixtures}:{fixtures:Fixture[];setFixtures:(f:Fixture[])=>void}) {
  const [libraryTab,setLibraryTab]=useState("PROFILES");
  const [query,setQuery]=useState("");
  const [universe,setUniverse]=useState("1");
  const [address,setAddress]=useState("97");
  const [count,setCount]=useState("1");
  const [list,setList]=useState(false);
  const filtered=fixtureLibrary.filter(x=>x.toLowerCase().includes(query.toLowerCase()));
  function patch(name:string) { const moving=name.includes("Moving"); const id=Math.max(0,...fixtures.map(f=>f.id))+1; const channels=moving?16:name.includes("Matrix")?60:8; const next={id,name:(name.includes("LED")?"LED PAR ":"MOVING HEAD ")+id,kind:moving?"BEAM 150":name,address:Number(address),channels,color:moving?"#6c9ebd":"#d8b44b",x:12+(id%5)*15,y:moving?70:25,selected:true}; setFixtures([...fixtures.map(f=>({...f,selected:false})),next]); setAddress(String(Number(address)+channels)); }
  return <div className="setup-workspace">
    <aside className="library-panel">
      <div className="panel-tabs">{["LIBRARY","GROUPS"].map(t=><button className={libraryTab===(t==="LIBRARY"?"PROFILES":t)?"active":""} onClick={()=>setLibraryTab(t==="LIBRARY"?"PROFILES":t)}>{t}</button>)}</div>
      {libraryTab==="PROFILES"?<><div className="library-search"><input value={query} onChange={e=>setQuery(e.target.value)} placeholder="Search fixture profiles…"/><button>⌕</button></div><div className="library-subtabs">{["PROFILES","MATRIX","STRIP"].map(t=><button className={t==="PROFILES"?"active":""}>{t}</button>)}</div><div className="library-list">{filtered.map(name=><button key={name} onDoubleClick={()=>patch(name)} onClick={()=>setQuery(name)}><span className="profile-icon">◈</span><span>{name}<small>SSL2 · Fixture profile</small></span><b>›</b></button>)}</div><div className="patch-form"><div className="form-title">PATCH OPTIONS</div><label>DMX UNIVERSE<select value={universe} onChange={e=>setUniverse(e.target.value)}><option>1</option><option>2</option><option>3</option><option>4</option></select></label><label>STARTING ADDRESS<input value={address} onChange={e=>setAddress(e.target.value)}/></label><label>NUMBER OF FIXTURES<input value={count} onChange={e=>setCount(e.target.value)}/></label><label>INDEX<input value={String(fixtures.length+1)} readOnly/></label><button className="primary-button" onClick={()=>patch(filtered[0]||"LED PAR RGBW")}>PATCH FIXTURE</button></div></>:<div className="group-list"><button className="group-selected">◉ All Fixtures <b>{fixtures.length}</b></button><button>◉ LED PARs <b>4</b></button><button>◉ Moving Heads <b>4</b></button><button className="add-group">＋ CREATE GROUP</button></div>}
    </aside>
    <section className="patch-area"><div className="workspace-heading"><div><span>SETUP / PATCH</span><h1>Fixture patch</h1></div><div className="heading-actions"><button onClick={()=>setList(false)} className={!list?"selected":""}>GRID</button><button onClick={()=>setList(true)} className={list?"selected":""}>LIST</button><button>⋯</button></div></div>
      <div className="universe-strip"><label>VIEW UNIVERSE <select><option>Universe 1</option><option>Universe 2</option></select></label><span>512 CHANNELS</span><span>{fixtures.length} FIXTURES PATCHED</span></div>
      {list?<div className="patch-table"><div className="patch-table-head"><span>FIXTURE</span><span>PROFILE / MODE</span><span>UNIVERSE</span><span>ADDRESS</span><span>CHANNELS</span></div>{fixtures.map(f=><div className="patch-table-row"><b>{f.name}</b><span>{f.kind}</span><span>U1</span><span>{f.address}</span><span>{f.channels}</span></div>)}</div>:<div className="dmx-grid"><div className="channel-ruler">{Array.from({length:16},(_,i)=><span>{i*32+1}–{i*32+32}</span>)}</div>{Array.from({length:16},(_,row)=><div className="dmx-row" key={row}>{Array.from({length:32},(_,col)=>{const ch=row*32+col+1;const fixture=fixtures.find(f=>ch>=f.address&&ch<f.address+f.channels);return <button key={ch} className={fixture?"occupied":""} title={fixture?fixture.name+" · channel "+(ch-fixture.address+1):"Channel "+ch}><small>{ch}</small>{fixture&&ch===fixture.address?<b>{fixture.name}</b>:null}</button>})}</div>)}</div>}
      <div className="setup-bottom"><FixtureStage fixtures={fixtures} setFixtures={setFixtures} compact/><aside className="properties-panel"><div className="panel-title">FIXTURE PROPERTIES</div><div className="property-row"><span>Selected fixture</span><b>{fixtures.find(f=>f.selected)?.name||"—"}</b></div><div className="property-row"><span>DMX address</span><b>{fixtures.find(f=>f.selected)?.address??"—"}</b></div><div className="property-row"><span>Channel count</span><b>{fixtures.find(f=>f.selected)?.channels??"—"}</b></div><div className="property-actions"><button>DIMMER LIMITS</button><button>MOVEMENT LIMITS</button></div></aside></div>
    </section>
  </div>;
}

function SceneButton({scene,onPlay,onSelect,selected}:{scene:Scene;onPlay:()=>void;onSelect:()=>void;selected:boolean}) {
  return <div className={"scene-button "+(selected?"scene-selected":"")} style={{"--scene-color":scene.color} as CSSProperties & { "--scene-color": string }}><button className="scene-trigger" onClick={onPlay} title="Play / stop scene"><i>{scene.playing?"Ⅱ":"▶"}</i><span>{scene.name}</span><small>{scene.type}</small></button><button className="scene-edit" onClick={onSelect} title="Select scene for editing">▮</button><span className="scene-state" /></div>;
}

function Fader({label,value,onChange,unit="%"}:{label:string;value:number;onChange:(v:number)=>void;unit?:string}) {
  return <div className="fader"><div className="fader-head"><span>{label}</span><button>{value}{unit}</button></div><input aria-label={label} type="range" min="0" max="255" value={value} onChange={e=>onChange(Number(e.target.value))}/><div className="fader-scale"><span>0</span><span>255</span></div></div>;
}

function ControlWorkspace({fixtures,setFixtures}:{fixtures:Fixture[];setFixtures:(f:Fixture[])=>void}) {
  const [banks,setBanks]=useState([{id:1,name:"Colours"},{id:2,name:"Beam FX"},{id:3,name:"Movement"}]);
  const [bank,setBank]=useState(1);
  const [scenes,setScenes]=useState(initialScenes);
  const [selectedScene,setSelectedScene]=useState(1);
  const [feature,setFeature]=useState<Feature>("DIMMER");
  const [inspector,setInspector]=useState("PROPERTIES");
  const [live,setLive]=useState(false);
  const [values,setValues]=useState({DIMMER:210,RED:255,GREEN:130,BLUE:65,PAN:127,TILT:127,GOBO:0,STROBE:0});
  const [mixer,setMixer]=useState(false);
  const scene=scenes.find(s=>s.id===selectedScene)||scenes[0];
  const selected=fixtures.filter(f=>f.selected);
  const visibleScenes=useMemo(()=>scenes.filter((_,i)=>bank===1?i<4:bank===2?i>=4&&i<7:i>=7),[scenes,bank]);
  function setValue(k:keyof typeof values,v:number){setValues(s=>({...s,[k]:v}));}
  return <div className="control-workspace">
    <section className="scene-rack"><div className="bank-tabs">{banks.map(b=><button key={b.id} className={bank===b.id?"active":""} onClick={()=>setBank(b.id)}>{b.name}<span>⌄</span></button>)}<button className="add-bank" onClick={()=>{const id=Math.max(...banks.map(b=>b.id))+1;setBanks([...banks,{id,name:"New Bank "+id}]);setBank(id);}}>＋</button></div>
      <div className="bank-toolbar"><strong>{banks.find(b=>b.id===bank)?.name}</strong><div><button>Ⅱ</button><button>◀</button><button>▶</button><button onClick={()=>setScenes([...scenes,{id:Math.max(...scenes.map(s=>s.id))+1,name:"New Scene",type:"STATIC",color:"#788d9c",playing:false}])}>＋</button></div><span>{visibleScenes.length} SCENES</span></div>
      <div className="scene-grid">{visibleScenes.map(s=><SceneButton key={s.id} scene={s} selected={selectedScene===s.id} onSelect={()=>setSelectedScene(s.id)} onPlay={()=>setScenes(scenes.map(x=>({...x,playing:x.id===s.id?!x.playing:x.playing})))}/>)}</div>
    </section>
    <div className="control-main">
      <section className="programmer-column"><div className="programmer-header"><div className="mode-toggle"><button className={!live?"active":""} onClick={()=>setLive(false)}>EDIT</button><button className={live?"active live-active":""} onClick={()=>setLive(true)}>LIVE</button></div><div className="programmer-tools"><button title="Beam on">☼</button><button title="Beam off">◌</button><button title="Centre beam">⊙</button><button title="Reset">↶</button><button title="Selections">▣</button></div><span className="selected-count">{selected.length} SELECTED</span></div>
        <div className="programmer-content"><div className="fixture-pane"><div className="pane-title">FIXTURES <button>⋯</button></div><div className="fixture-groups"><button className="active">ALL <small>{fixtures.length}</small></button><button>LED PARS <small>4</small></button><button>MOVING HEADS <small>4</small></button></div><FixtureStage fixtures={fixtures} setFixtures={setFixtures} compact/></div>
          <div className="attribute-pane"><div className="feature-tabs">{features.map(f=><button key={f} className={feature===f?"active":""} onClick={()=>setFeature(f)}>{f}</button>)}</div><div className="attribute-controls">
            {feature==="DIMMER"&&<><div className="attribute-section"><b>DIMMER</b><div className="preset-row"><button className="preset-active">FULL</button><button>50%</button><button>25%</button><button>OFF</button></div><Fader label="DIMMER" value={values.DIMMER} onChange={v=>setValue("DIMMER",v)}/></div><div className="attribute-section"><b>SHUTTER</b><div className="preset-row"><button className="preset-active">OPEN</button><button>STROBE</button><button>CLOSED</button></div></div></>}
            {feature==="COLOR"&&<><div className="color-control"><div className="color-wheel"/><div className="color-values"><Fader label="RED" value={values.RED} onChange={v=>setValue("RED",v)} unit=""/><Fader label="GREEN" value={values.GREEN} onChange={v=>setValue("GREEN",v)} unit=""/><Fader label="BLUE" value={values.BLUE} onChange={v=>setValue("BLUE",v)} unit=""/></div></div><div className="preset-row"><button>WHITE</button><button>WARM</button><button>COOL</button><button>＋ SAVE</button></div></>}
            {feature==="POSITION"&&<><div className="xy-grid"><span className="xy-dot"/></div><div className="xy-values"><Fader label="PAN" value={values.PAN} onChange={v=>setValue("PAN",v)} unit=""/><Fader label="TILT" value={values.TILT} onChange={v=>setValue("TILT",v)} unit=""/></div><div className="preset-row"><button>CENTRE</button><button>TOP</button><button>FAN</button></div></>}
            {feature==="FADERS"&&<div className="raw-faders">{["DIMMER","PAN","TILT","RED","GREEN","BLUE","GOBO","STROBE"].map((k,i)=><Fader key={k} label={(i+1).toString().padStart(2,"0")+" · "+k} value={values[k as keyof typeof values]} onChange={v=>setValue(k as keyof typeof values,v)} unit=""/>)}</div>}
            {!["DIMMER","COLOR","POSITION","FADERS"].includes(feature)&&<div className="placeholder-controls"><b>{feature} CONTROLS</b><p>Controls are generated from the selected fixture profiles.</p><div className="preset-row"><button>OPEN</button><button>PRESET 1</button><button>PRESET 2</button><button>OFF</button></div><Fader label={feature+" VALUE"} value={values.GOBO} onChange={v=>setValue("GOBO",v)} unit=""/></div>}
          </div></div>
        </div>
        <div className="bottom-transport"><button>◀ PREVIOUS</button><button>Ⅱ PAUSE</button><button>STOP ALL</button><button>RESET LIVE EDITS</button><span>SCENE: {scene.name}</span></div>
      </section>
      <aside className="scene-inspector"><div className="inspector-tabs">{["PROPERTIES","CONTENTS","ADVANCED"].map(t=><button className={inspector===t?"active":""} onClick={()=>setInspector(t)}>{t}</button>)}</div>
        {inspector==="PROPERTIES"?<><div className="inspector-scene"><span>SELECTED SCENE</span><strong>{scene.name}</strong><small>{scene.type}</small></div><div className="dial-grid">{[["DIMMER","100%"],["SPEED","1.00"],["PHASE","0°"],["SIZE","100%"]].map(([l,v])=><div className="dial-item"><div className="dial-face"><i/></div><b>{l}</b><small>{v}</small></div>)}</div><div className="inspector-group"><b>PLAYBACK</b><div className="playback-bar"><i/></div><div className="playback-times"><span>00m00s00</span><span>00m08s00</span></div><div className="playback-buttons"><button>◀</button><button>Ⅱ</button><button>▶</button><button>↔</button></div></div><div className="inspector-group"><b>DRIVING MODE</b><select><option>Off</option><option>BeatGO</option><option>BPM</option><option>Pulse</option></select></div><div className="inspector-group"><b>DURATION</b><input defaultValue="00:08.00"/></div><div className="inspector-group"><b>FADE IN / OUT</b><div className="two-inputs"><input defaultValue="0.0 s"/><input defaultValue="0.0 s"/></div></div></>:inspector==="CONTENTS"?<div className="inspector-group"><b>SCENE CONTENTS</b><p>{scene.type==="STATIC"?"Static fixture values are stored in this scene.":scene.type+" parameters and assigned fixtures."}</p><button className="outline-button">EDIT SCENE CONTENTS</button></div>:<div className="inspector-group"><b>ADVANCED PLAYBACK</b><label>SCENE PRIORITY<select><option>Normal</option><option>High</option><option>Low</option></select></label><label>LOOP<select><option>Always loop</option><option>Play N times</option></select></label><label>RELEASE MODE<select><option>Bank</option><option>All</option><option>Off</option><option>Outside bank</option></select></label></div>}
      </aside>
    </div>
    <div className="control-footer"><button onClick={()=>setMixer(!mixer)} className={mixer?"active":""}>▥ LIVE MIXER</button><span>EDIT: {scene.name}</span><span>FIXTURES: {selected.length}</span><span>OUTPUT ENGINE: VIRTUAL</span></div>
    {mixer&&<div className="mixer-drawer"><div className="mixer-title">LIVE MIXER <button onClick={()=>setMixer(false)}>×</button></div>{["ALL","LED PARS","MOVING HEADS"].map(g=><div className="mixer-strip"><b>{g}</b><Fader label="DIMMER" value={180} onChange={()=>{}}/><div className="mixer-knobs"><span>HUE ◉</span><span>SAT ◉</span></div><div className="mixer-actions"><button>FLASH</button><button>FULL</button><button>BLACKOUT</button></div></div>)}</div>}
  </div>;
}

function TouchWorkspace() {
  const [edit,setEdit]=useState(true);
  const [page,setPage]=useState(1);
  const [controls,setControls]=useState([{id:1,type:"FADER",name:"MASTER DIMMER",x:0,y:0},{id:2,type:"DIAL",name:"SPEED",x:1,y:0},{id:3,type:"BUTTON",name:"WARM WASH",x:2,y:0},{id:4,type:"BUTTON",name:"COOL WASH",x:3,y:0},{id:5,type:"BUTTON",name:"BLACKOUT",x:2,y:1}]);
  const add=(type:string)=>setControls([...controls,{id:Math.max(0,...controls.map(c=>c.id))+1,type,name:"NEW "+type,x:controls.length%6,y:Math.floor(controls.length/6)}]);
  return <div className="touch-workspace"><div className="touch-toolbar"><div className="touch-pages"><button className="active">Page {page}</button><button onClick={()=>setPage(page+1)}>＋</button></div><div className="touch-zoom"><button>⊖</button><span/><button>⊕</button><button>FIT</button></div><button className={edit?"edit-on":"edit-off"} onClick={()=>setEdit(!edit)}>{edit?"EDIT ON":"EDIT OFF"}</button></div><div className="touch-content"><div className={"touch-grid "+(edit?"editing":"")}>{controls.map(c=><div className={"touch-control "+c.type.toLowerCase()} style={{gridColumn:(c.x%6)+1,gridRow:(c.y%4)+1}}><span>{c.name}</span>{c.type==="FADER"?<input type="range" min="0" max="100" defaultValue="70"/>:c.type==="DIAL"?<div className="touch-dial"/>:c.type==="BUTTON"?<button onClick={()=>{}}>{c.name}</button>:<span/>}{edit&&<button className="remove-control" onClick={()=>setControls(controls.filter(x=>x.id!==c.id))}>×</button>}</div>)}</div><aside className="touch-library"><b>ADD CONTROLS</b>{["LABEL","IMAGE","BUTTON","FADER","DIAL","INCREMENTAL WHEEL","COLOUR WHEEL","XY GRID"].map(t=><button onClick={()=>add(t)}>{t}</button>)}<div className="touch-note">Drag controls onto the grid. Controls can be resized and mapped to functions.</div></aside></div></div>;
}

export default function App() {
  const [workspace,setWorkspace]=useState<Workspace>("control");
  const [fixtures,setFixtures]=useState(initialFixtures);
  return <div className="app-shell"><TopBar workspace={workspace} setWorkspace={setWorkspace}/><main className="app-main">
    {workspace==="setup"?<SetupWorkspace fixtures={fixtures} setFixtures={setFixtures}/>:workspace==="control"?<ControlWorkspace fixtures={fixtures} setFixtures={setFixtures}/>:<TouchWorkspace/>}
  </main><footer className="global-status"><span><i className="status-dot green"/>PROJECT SAVED LOCALLY · DEMO DATA</span><span>UNIVERSE 1 · 512 CHANNELS</span><span>VIRTUAL OUTPUT · NO HARDWARE TRANSMISSION</span></footer></div>;
}
