import { Grid2X2, Pin, PinOff, Search, X } from "lucide-react";
import { convertFileSrc } from "@tauri-apps/api/core";
import { useEffect, useState, type CSSProperties } from "react";
import { errorMessage, ipc } from "../lib/ipc";
import type { AppHit, DockPosition } from "../types/lucent";

/** Linux application menu backed by XDG .desktop entries and GIO launch semantics. */
export function LinuxLauncherButton({ position }: { position: DockPosition }) {
  const [open,setOpen]=useState(false);
  const [query,setQuery]=useState("");
  const [apps,setApps]=useState<AppHit[]>([]);
  const [error,setError]=useState<string|null>(null);
  const [loading,setLoading]=useState(false);
  const [pinned,setPinned]=useState<string[]>([]);

  useEffect(()=>{
    if(!open)return;
    let alive=true;
    const timer=window.setTimeout(()=>{
      setLoading(true);
      ipc.searchInstalledApps(query).then(result=>{
        if(!alive)return;
        setApps(result.slice(0,60));
        setError(null);
      }).catch(e=>alive&&setError(errorMessage(e))).finally(()=>alive&&setLoading(false));
    },90);
    return()=>{alive=false;window.clearTimeout(timer);};
  },[open,query]);

  useEffect(()=>{
    if(!open)return;
    let alive=true;
    ipc.linuxPinnedApps().then(items=>alive&&setPinned(items.map(item=>item.path))).catch(()=>undefined);
    return()=>{alive=false;};
  },[open]);

  const togglePin=(app:AppHit)=>{
    const next=!pinned.includes(app.path);
    void ipc.linuxSetAppPinned(app.path,next).then(items=>setPinned(items.map(item=>item.path))).catch(e=>setError(errorMessage(e)));
  };

  const popupPosition:CSSProperties=position==="bottom"
    ?{bottom:"calc(100% + 12px)",left:0}
    :position==="top"
    ?{top:"calc(100% + 12px)",left:0}
    :position==="left"
    ?{left:"calc(100% + 12px)",top:0}
    :{right:"calc(100% + 12px)",top:0};

  const launch=(app:AppHit)=>{
    void ipc.launchApp(app.path).then(()=>setOpen(false)).catch(e=>setError(errorMessage(e)));
  };

  return <div className="relative z-[80] shrink-0" data-no-drag>
    <button
      type="button"
      data-testid="linux-applications-button"
      className="lb-winbtn lb-focus flex shrink-0 items-center justify-center"
      title="Applications"
      aria-label="Applications"
      aria-haspopup="dialog"
      aria-expanded={open}
      onClick={()=>{setOpen(v=>!v);setQuery("");setError(null);}}
    >
      <Grid2X2 size={20} strokeWidth={1.8}/>
    </button>
    {open&&<div
      role="dialog"
      aria-label="Installed applications"
      className="absolute z-[300] flex flex-col overflow-hidden rounded-2xl p-3"
      style={{...popupPosition,width:320,maxHeight:440,background:"var(--lb-menu)",color:"var(--lb-text)",border:"1px solid var(--lb-border)",boxShadow:"var(--lb-shadow)",backdropFilter:"blur(28px)"}}
      onPointerDown={e=>e.stopPropagation()}
    >
      <div className="mb-2 flex items-center gap-2">
        <div className="flex min-w-0 flex-1 items-center gap-2 rounded-xl px-3 py-2" style={{background:"rgb(128 128 128 / 0.14)"}}>
          <Search size={16}/>
          <input autoFocus value={query} onChange={e=>setQuery(e.target.value)} placeholder="Search applications" className="min-w-0 flex-1 bg-transparent text-sm outline-none" />
        </div>
        <button type="button" aria-label="Close applications" onClick={()=>setOpen(false)} className="rounded-lg p-2 hover:bg-white/10"><X size={16}/></button>
      </div>
      <div className="min-h-0 flex-1 overflow-y-auto">
        {loading&&<div className="px-2 py-3 text-xs opacity-60">Searching installed applications…</div>}
        {!loading&&apps.length===0&&!error&&<div className="px-2 py-4 text-xs opacity-60">No matching applications</div>}
        {apps.map(app=><div key={app.path} className="flex items-center gap-1 rounded-xl px-1 hover:bg-white/10">
          <button type="button" onClick={()=>launch(app)} className="flex min-w-0 flex-1 items-center gap-3 px-1.5 py-2 text-left">
            <span className="flex h-9 w-9 shrink-0 items-center justify-center overflow-hidden rounded-lg" style={{background:"rgb(128 128 128 / 0.12)"}}>{app.icon ? <img src={convertFileSrc(app.icon)} alt="" className="h-7 w-7 object-contain" draggable={false}/> : <span className="text-sm font-semibold">{app.name.trim().charAt(0).toLocaleUpperCase()}</span>}</span>
            <span className="min-w-0 flex-1 truncate text-sm">{app.name}</span>
          </button>
          <button type="button" aria-label={pinned.includes(app.path)?"Unpin application":"Pin application"} title={pinned.includes(app.path)?"Unpin from dock":"Pin to dock"} onClick={()=>togglePin(app)} className="rounded-lg p-2 opacity-60 hover:bg-white/10 hover:opacity-100">
            {pinned.includes(app.path)?<PinOff size={15}/>:<Pin size={15}/>}
          </button>
        </div>)}
        {error&&<div role="alert" className="px-2 py-2 text-xs" style={{color:"var(--lb-red)"}}>{error}</div>}
      </div>
      <div className="mt-2 border-t pt-2 text-[10px] opacity-50" style={{borderColor:"var(--lb-border)"}}>Linux applications · XDG / GIO</div>
    </div>}
  </div>;
}