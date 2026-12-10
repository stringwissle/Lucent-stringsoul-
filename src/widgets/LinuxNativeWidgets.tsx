import { ListOrdered, MemoryStick } from "lucide-react";
import { useEffect, useState } from "react";
import { WidgetCard } from "../components/ui";
import { ipc, type LinuxHostSnapshot, type LinuxProcessInfo } from "../lib/ipc";
import type { WidgetProps } from "../types/lucent";

const KIB = 1024;
const GIB = KIB * KIB;

export function LinuxMemoryWidget({ span }: WidgetProps) {
  const [snapshot, setSnapshot] = useState<LinuxHostSnapshot | null>(null);
  useEffect(() => {
    let alive = true;
    const refresh = () => void ipc.linuxHostSnapshot().then((value) => alive && setSnapshot(value)).catch(() => undefined);
    refresh();
    const timer = window.setInterval(refresh, 15000);
    return () => { alive = false; window.clearInterval(timer); };
  }, []);
  const total = snapshot ? snapshot.memory_total_kib / GIB : 0;
  const used = snapshot ? (snapshot.memory_total_kib - snapshot.memory_available_kib) / GIB : 0;
  const percent = snapshot?.memory_used_percent ?? 0;
  return (
    <WidgetCard span={span} title="Linux memory usage" className="min-w-0 flex-col items-stretch justify-center gap-2">
      <div className="flex items-center justify-between gap-2">
        <span className="flex items-center gap-1.5 text-xs font-medium"><MemoryStick size={14}/> Memory</span>
        <strong className="text-sm tabular-nums">{snapshot ? `${percent.toFixed(0)}%` : "—"}</strong>
      </div>
      <div className="h-1.5 overflow-hidden rounded-full" style={{ background: "var(--lb-track)" }}>
        <div className="h-full rounded-full transition-[width] duration-500" style={{ width: `${Math.max(0, Math.min(100, percent))}%`, background: "var(--lb-accent)" }}/>
      </div>
      <span className="text-[10px] tabular-nums" style={{ color: "var(--lb-muted)" }}>{snapshot ? `${used.toFixed(1)} / ${total.toFixed(1)} GiB used` : "Reading /proc/meminfo…"}</span>
    </WidgetCard>
  );
}

export function LinuxTopProcessesWidget({ span }: WidgetProps) {
  const [processes, setProcesses] = useState<LinuxProcessInfo[]>([]);
  useEffect(() => {
    let alive = true;
    const refresh = () => void ipc.linuxProcessSnapshot(5).then((value) => alive && setProcesses(value)).catch(() => undefined);
    refresh();
    const timer = window.setInterval(refresh, 12000);
    return () => { alive = false; window.clearInterval(timer); };
  }, []);
  return (
    <WidgetCard span={span} title="Largest Linux processes by resident memory" className="min-w-0 flex-col items-stretch justify-center gap-1.5">
      <div className="mb-0.5 flex items-center gap-1.5 text-xs font-medium"><ListOrdered size={14}/> Top memory processes</div>
      {processes.length === 0 ? <span className="text-[10px]" style={{ color: "var(--lb-muted)" }}>Reading process table…</span> :
        processes.slice(0, 4).map((process) => (
          <div key={process.pid} className="flex min-w-0 items-center justify-between gap-2 text-[10px]">
            <span className="min-w-0 truncate">{process.name}</span>
            <span className="shrink-0 tabular-nums" style={{ color: "var(--lb-muted)" }}>{(process.resident_memory_kib / KIB).toFixed(0)} MiB</span>
          </div>
        ))}
    </WidgetCard>
  );
}
