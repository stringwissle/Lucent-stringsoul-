import { AppWindow, Grid2X2, Lock, LogOut, Moon, Pin, PinOff, Power, RotateCcw, Search, X } from "lucide-react";
import { useEffect, useMemo, useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { errorMessage, ipc } from "../lib/ipc";
import type { AppHit } from "../types/lucent";

type SessionAction = "logout" | "lock" | "suspend" | "restart" | "shutdown";

/** Full-screen-centred Linux launcher hosted in its own native auxiliary window. */
export function LinuxLauncherWindow() {
  const [query, setQuery] = useState("");
  const [apps, setApps] = useState<AppHit[]>([]);
  const [pinned, setPinned] = useState<string[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState<SessionAction | null>(null);
  const [confirm, setConfirm] = useState<"restart" | "shutdown" | null>(null);

  useEffect(() => {
    let alive = true;
    Promise.all([ipc.searchInstalledApps(""), ipc.linuxPinnedApps()])
      .then(([catalog, pins]) => {
        if (!alive) return;
        setApps(catalog);
        setPinned(pins.map((app) => app.path));
        setError(null);
      })
      .catch((reason) => alive && setError(errorMessage(reason)))
      .finally(() => alive && setLoading(false));
    const keydown = (event: KeyboardEvent) => {
      if (event.key === "Escape") void getCurrentWindow().close();
    };
    window.addEventListener("keydown", keydown);
    return () => {
      alive = false;
      window.removeEventListener("keydown", keydown);
    };
  }, []);

  const filtered = useMemo(() => {
    const needle = query.trim().toLocaleLowerCase();
    const matches = needle ? apps.filter((app) => app.name.toLocaleLowerCase().includes(needle)) : apps;
    return [...matches].sort((a, b) => Number(pinned.includes(b.path)) - Number(pinned.includes(a.path)) || a.name.localeCompare(b.name));
  }, [apps, pinned, query]);

  const launch = (app: AppHit) => {
    void ipc.launchApp(app.path).then(() => getCurrentWindow().close()).catch((reason) => setError(errorMessage(reason)));
  };

  const togglePin = (app: AppHit) => {
    const next = !pinned.includes(app.path);
    void ipc.linuxSetAppPinned(app.path, next)
      .then((items) => setPinned(items.map((item) => item.path)))
      .catch((reason) => setError(errorMessage(reason)));
  };

  const runAction = (action: SessionAction) => {
    if ((action === "restart" || action === "shutdown") && confirm !== action) {
      setConfirm(action);
      return;
    }
    setBusy(action);
    setError(null);
    void ipc.linuxSessionAction(action)
      .then(() => setConfirm(null))
      .catch((reason) => setError(errorMessage(reason)))
      .finally(() => setBusy(null));
  };

  const actions: { id: SessionAction; label: string; Icon: typeof Lock; danger?: boolean }[] = [
    { id: "lock", label: "Lock screen", Icon: Lock },
    { id: "suspend", label: "Sleep", Icon: Moon },
    { id: "logout", label: "Log out", Icon: LogOut },
    { id: "restart", label: "Restart", Icon: RotateCcw, danger: true },
    { id: "shutdown", label: "Shut down", Icon: Power, danger: true },
  ];

  return (
    <main className="flex h-screen w-screen items-center justify-center p-5" style={{ background: "rgb(5 8 14 / 0.36)", color: "var(--lb-text)", backdropFilter: "blur(16px)" }}>
      <section role="dialog" aria-label="Lucent applications" className="flex h-full w-full max-w-5xl flex-col overflow-hidden rounded-[28px] border p-5 sm:p-7"
        style={{ background: "var(--lb-menu)", borderColor: "var(--lb-border)", boxShadow: "var(--lb-shadow)", backdropFilter: "blur(32px)" }}>
        <header className="mb-5 flex items-center gap-3">
          <div className="flex h-11 w-11 items-center justify-center rounded-2xl" style={{ background: "var(--lb-card)", color: "var(--lb-accent)" }}><Grid2X2 size={22}/></div>
          <div className="min-w-0 flex-1">
            <div className="text-lg font-semibold tracking-tight">Lucent StringSoul</div>
            <div className="text-xs" style={{ color: "var(--lb-muted)" }}>Linux applications and session controls</div>
          </div>
          <button type="button" aria-label="Close launcher" onClick={() => void getCurrentWindow().close()} className="rounded-xl p-2 hover:bg-white/10"><X size={19}/></button>
        </header>

        <label className="mb-5 flex items-center gap-3 rounded-2xl border px-4 py-3" style={{ background: "var(--lb-card)", borderColor: "var(--lb-card-border)" }}>
          <Search size={19} style={{ color: "var(--lb-muted)" }}/>
          <input autoFocus value={query} onChange={(event) => setQuery(event.target.value)} placeholder="Search installed applications…" className="min-w-0 flex-1 bg-transparent text-sm outline-none" />
          <span className="hidden text-[11px] sm:block" style={{ color: "var(--lb-faint)" }}>ESC to close</span>
        </label>

        <div className="mb-3 flex items-center justify-between">
          <h2 className="text-sm font-semibold">{query ? "Search results" : "All applications"}</h2>
          <span className="text-xs" style={{ color: "var(--lb-muted)" }}>{filtered.length} apps</span>
        </div>

        <div className="min-h-0 flex-1 overflow-y-auto pr-1">
          {loading && <p className="py-8 text-center text-sm" style={{ color: "var(--lb-muted)" }}>Loading installed applications…</p>}
          {!loading && filtered.length === 0 && <div className="py-12 text-center"><AppWindow size={28} className="mx-auto mb-2 opacity-40"/><p className="text-sm" style={{ color: "var(--lb-muted)" }}>No matching applications</p></div>}
          <div className="grid grid-cols-3 gap-2 sm:grid-cols-4 md:grid-cols-5 lg:grid-cols-6">
            {filtered.map((app) => (
              <div key={app.path} className="group relative">
                <button type="button" onClick={() => launch(app)} title={app.name} className="flex min-h-28 w-full flex-col items-center justify-center gap-2 rounded-2xl px-2 py-3 text-center transition hover:-translate-y-0.5"
                  style={{ background: "var(--lb-card)" }}>
                  <span className="flex h-12 w-12 items-center justify-center overflow-hidden rounded-xl" style={{ background: "rgb(128 128 128 / 0.12)" }}>
                    {app.icon ? <img src={app.icon} alt="" className="h-9 w-9 object-contain" draggable={false}/> : <span className="text-xl font-semibold">{app.name.trim().charAt(0).toLocaleUpperCase()}</span>}
                  </span>
                  <span className="line-clamp-2 text-xs leading-tight">{app.name}</span>
                </button>
                <button type="button" aria-label={pinned.includes(app.path) ? "Unpin application" : "Pin application"} title={pinned.includes(app.path) ? "Unpin from dock" : "Pin to dock"}
                  onClick={() => togglePin(app)} className="absolute right-1 top-1 rounded-lg p-1.5 opacity-0 transition group-hover:opacity-100 focus:opacity-100" style={{ background: "var(--lb-menu)" }}>
                  {pinned.includes(app.path) ? <PinOff size={13}/> : <Pin size={13}/>}
                </button>
              </div>
            ))}
          </div>
        </div>

        {error && <p role="alert" className="mt-3 rounded-xl px-3 py-2 text-xs" style={{ color: "var(--lb-red)", background: "rgb(220 60 60 / 0.1)" }}>{error}</p>}

        <footer className="mt-5 border-t pt-4" style={{ borderColor: "var(--lb-border)" }}>
          <div className="mb-2 flex items-center justify-between"><h2 className="text-xs font-semibold uppercase tracking-wider" style={{ color: "var(--lb-muted)" }}>Power and session</h2>{confirm && <span className="text-xs" style={{ color: "var(--lb-red)" }}>Tap {confirm} again to confirm</span>}</div>
          <div className="grid grid-cols-5 gap-2">
            {actions.map(({ id, label, Icon, danger }) => (
              <button key={id} type="button" disabled={busy !== null} onClick={() => runAction(id)} className="flex flex-col items-center gap-2 rounded-xl px-2 py-3 text-xs transition hover:bg-white/10 disabled:opacity-40"
                style={{ color: danger ? "var(--lb-red)" : "var(--lb-text)" }}>
                <Icon size={19}/><span>{busy === id ? "Working…" : label}</span>
              </button>
            ))}
          </div>
        </footer>
      </section>
    </main>
  );
}
