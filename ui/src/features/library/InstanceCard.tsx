import { Play, Square, Trash2, Crosshair, Pencil } from "lucide-react";
import type { Instance, Profile } from "../../lib/types";
import { IconButton } from "../../components/Button";
import { Sparkline } from "../../components/Sparkline";
import { useInstanceMetric, useMetrics } from "../../lib/metrics";

const presetLabel = { game: "Game", game_no_net: "Chặn Internet", app: "Ứng dụng" } as const;

export function InstanceCard({
  instance, profile, running, pids, busy, onPlay, onStop, onDelete, onFocus, onEdit,
}: {
  instance: Instance;
  profile?: Profile;
  running: boolean;
  pids: number[];
  busy: boolean;
  onPlay: () => void;
  onStop: () => void;
  onDelete: () => void;
  onFocus: () => void;
  onEdit: () => void;
}) {
  const m = useInstanceMetric(instance.id);
  const hist = useMetrics((s) => s.history[instance.id]);
  return (
    <div className="rounded-xl border border-line bg-surface p-4 transition hover:border-accent/40">
      <div className="mb-3 flex items-center gap-2">
        <span className={`h-2.5 w-2.5 shrink-0 rounded-full ${running ? "bg-success" : "bg-muted/50"}`} title={running ? "Đang chạy" : "Đã dừng"} />
        <span className="min-w-0 flex-1 truncate font-semibold">{instance.displayName}</span>
      </div>
      <div className="mb-3 flex flex-wrap items-center gap-1.5">
        {profile && (
          <span className="inline-flex items-center gap-1.5 rounded-full bg-surface-2 px-2 py-0.5 text-[11px]">
            <span className="h-2 w-2 rounded-full" style={{ background: profile.color }} />{profile.name}
          </span>
        )}
        <span className="rounded-full bg-surface-2 px-2 py-0.5 text-[11px] text-muted">{presetLabel[instance.preset]}</span>
        {instance.autoRestart && <span className="rounded-full bg-surface-2 px-2 py-0.5 text-[11px] text-muted">Tự chạy lại</span>}
      </div>
      <div className="mb-3 truncate font-mono text-[11px] text-muted" title={instance.boxName}>
        {instance.boxName}{running && pids.length > 0 ? ` · PID ${pids.join(", ")}` : ""}
      </div>
      {running && m && (
        <div className="mb-3 grid grid-cols-2 gap-2 font-mono text-[11px]">
          <div>
            <div className="text-muted">CPU <span className="text-slate-200">{m.cpu.toFixed(1)}%</span></div>
            <Sparkline data={hist?.cpu ?? []} max={Math.max(10, ...(hist?.cpu ?? []))} width={90} />
          </div>
          <div>
            <div className="text-muted">RAM <span className="text-slate-200">{Math.round(m.memMb)} MB</span></div>
            <Sparkline data={hist?.mem ?? []} color="var(--color-accent)" width={90} />
          </div>
        </div>
      )}
      <div className="flex gap-1.5">
        <IconButton title="Chạy" variant="success" disabled={running || busy} onClick={onPlay}><Play size={14} /></IconButton>
        <IconButton title="Dừng" variant="subtle" disabled={!running || busy} onClick={onStop}><Square size={13} /></IconButton>
        <IconButton title="Focus" variant="subtle" disabled={!running} onClick={onFocus}><Crosshair size={14} /></IconButton>
        <IconButton title="Sửa" variant="subtle" onClick={onEdit}><Pencil size={14} /></IconButton>
        <div className="flex-1" />
        <IconButton title="Xóa instance" variant="danger" disabled={busy} onClick={onDelete}><Trash2 size={14} /></IconButton>
      </div>
    </div>
  );
}
