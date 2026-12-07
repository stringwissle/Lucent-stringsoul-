import { Monitor, X } from "lucide-react";
import { convertFileSrc } from "@tauri-apps/api/core";
import { useCallback, useEffect, useState } from "react";
import { errorMessage, ipc, type LinuxWindowInfo } from "../lib/ipc";
import type { AppHit, WidgetProps } from "../types/lucent";

/** Linux-native pinned launcher and running-window strip using XDG/GIO and X11/EWMH. */
export function LinuxRunningApps(_props: WidgetProps) {
  const [windows, setWindows] = useState<LinuxWindowInfo[]>([]);
  const [pinned, setPinned] = useState<AppHit[]>([]);
  const [error, setError] = useState<string | null>(null);
  const refresh = useCallback(async () => {
    try {
      const next = await ipc.linuxListWindows();
      const visible = next.filter((item) => item.title.trim().length > 0 && !/^Lucent(?: StringSoul)?$/i.test(item.title));
      setWindows((current) => {
        if (current.length === visible.length && current.every((item, index) =>
          item.id === visible[index].id && item.title === visible[index].title &&
          item.active === visible[index].active && item.processId === visible[index].processId)) return current;
        return visible;
      });
      setError(null);
    } catch (reason) {
      setError(errorMessage(reason));
    }
  }, []);

  useEffect(() => {
    void refresh();
    void ipc.linuxPinnedApps().then(setPinned).catch((reason) => setError(errorMessage(reason)));
    const timer = window.setInterval(() => {
      if (!document.hidden) void refresh();
    }, 4000);
    return () => window.clearInterval(timer);
  }, [refresh]);

  const unpin = (app: AppHit) => {
    void ipc.linuxSetAppPinned(app.path, false)
      .then(setPinned)
      .catch((reason) => setError(errorMessage(reason)));
  };

  return (
    <div className="flex max-w-[min(70vw,760px)] items-center gap-1.5 overflow-x-auto px-1 py-1" data-no-drag>
      {pinned.map((app) => (
        <button key={app.path} type="button"
          className="flex max-w-[150px] shrink-0 items-center gap-2 rounded-xl px-2.5 py-2 text-xs hover:bg-white/15"
          title={app.name} aria-label={`Launch ${app.name}`}
          style={{ background: "rgb(128 128 128 / 0.12)" }}
          onContextMenu={(event) => { event.preventDefault(); unpin(app); }}
          onClick={() => void ipc.launchApp(app.path).catch((reason) => setError(errorMessage(reason)))}>
          {app.icon ? <img src={convertFileSrc(app.icon)} alt="" className="h-5 w-5 shrink-0 object-contain" draggable={false}/> : <span className="h-5 w-5 shrink-0 rounded-md bg-white/10"/>}
          <span className="truncate">{app.name}</span>
        </button>
      ))}
      {windows.length === 0 && pinned.length === 0 && !error && (
        <div className="flex items-center gap-2 rounded-xl px-3 py-2 text-xs opacity-60">
          <Monitor size={15} /> No pinned or running applications
        </div>
      )}
      {windows.map((item) => (
        <div key={item.id} className="group flex max-w-[190px] shrink-0 items-center gap-1 rounded-xl px-2 py-1.5"
          style={{ background: item.active ? "rgb(128 128 128 / 0.22)" : "rgb(128 128 128 / 0.10)" }}>
          <button type="button" className="flex min-w-0 items-center gap-2 text-left text-xs"
            title={item.title} aria-label={`Focus ${item.title}`}
            onClick={() => void ipc.activateWindow(item.id).catch((reason) => setError(errorMessage(reason)))}>
            <Monitor size={15} className="shrink-0 opacity-70" />
            <span className="truncate">{item.title}</span>
          </button>
          <button type="button" className="rounded-md p-1 opacity-50 hover:bg-white/15 hover:opacity-100"
            title={`Close ${item.title}`} aria-label={`Close ${item.title}`}
            onClick={() => void ipc.closeAppWindow(item.id).then(refresh).catch((reason) => setError(errorMessage(reason)))}>
            <X size={12} />
          </button>
        </div>
      ))}
      {error && <span role="status" className="max-w-[220px] truncate px-2 text-[10px]" style={{ color: "var(--lb-red)" }}>{error}</span>}
    </div>
  );
}
