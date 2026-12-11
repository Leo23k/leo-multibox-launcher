import { Play, Square, Trash2, Crosshair, Pencil, Copy, Leaf } from "lucide-react";
import { groupHue } from "../../lib/format";
import type { Instance, Profile } from "../../lib/types";
import { IconButton } from "../../components/Button";
import { Sparkline } from "../../components/Sparkline";
import { useInstanceMetric, useMetrics } from "../../lib/metrics";
import { useT, type Key } from "../../i18n";

const presetLabel: Record<Instance["preset"], Key> = { game: "instance.presetGame", game_no_net: "instance.presetNoNet", app: "instance.presetApp" };

export function InstanceCard({
  instance, profile, running, pids, busy, onPlay, onStop, onDelete, onFocus, onEdit, onClone,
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
  onClone: () => void;
}) {
  const t = useT();
  const m = useInstanceMetric(instance.id);
  const hist = useMetrics((s) => s.history[instance.id]);
  return (
    <div className="rounded-xl border border-line bg-surface p-4 transition hover:border-accent/40">
      <div className="mb-3 flex items-center gap-2">
        <span className={`h-2.5 w-2.5 shrink-0 rounded-full ${running ? "bg-success" : "bg-muted/50"}`} title={running ? t("common.running") : t("common.stopped")} />
        <span className="min-w-0 flex-1 truncate font-semibold">{instance.displayName}</span>
      </div>
      <div className="mb-3 flex flex-wrap items-center gap-1.5">
        {profile && (
          <span className="inline-flex items-center gap-1.5 rounded-full bg-surface-2 px-2 py-0.5 text-[11px]">
            <span className="h-2 w-2 rounded-full" style={{ background: profile.color }} />{profile.name}
          </span>
        )}
        <span className="rounded-full bg-surface-2 px-2 py-0.5 text-[11px] text-muted">{t(presetLabel[instance.preset])}</span>
        {instance.deviceGroup != null && (
          <span
            className="rounded-full px-2 py-0.5 text-[11px]"
            style={{
              background: `hsl(${groupHue(instance.deviceGroup)} 60% 50% / 0.18)`,
              color: `hsl(${groupHue(instance.deviceGroup)} 70% 72%)`,
            }}
            title={t("instance.deviceTip")}
          >
            {t("instance.device", { n: instance.deviceGroup })}
          </span>
        )}
        {running && m?.eco && (
          <span className="inline-flex items-center gap-1 rounded-full bg-success/15 px-2 py-0.5 text-[11px] text-success" title={t("instance.ecoTip")}>
            <Leaf size={11} />Eco
          </span>
        )}
        {instance.autoRestart && <span className="rounded-full bg-surface-2 px-2 py-0.5 text-[11px] text-muted">{t("instance.autoRestart")}</span>}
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
        <IconButton title={t("instance.play")} variant="success" disabled={running || busy} onClick={onPlay}><Play size={14} /></IconButton>
        <IconButton title={t("common.stop")} variant="subtle" disabled={!running || busy} onClick={onStop}><Square size={13} /></IconButton>
        <IconButton title={t("common.focus")} variant="subtle" disabled={!running} onClick={onFocus}><Crosshair size={14} /></IconButton>
        <IconButton title={t("instance.edit")} variant="subtle" onClick={onEdit}><Pencil size={14} /></IconButton>
        <IconButton
          title={running ? t("instance.cloneStopFirst") : t("instance.clone")}
          variant="subtle"
          disabled={running}
          onClick={onClone}
        ><Copy size={14} /></IconButton>
        <div className="flex-1" />
        <IconButton title={t("instance.delete")} variant="danger" disabled={busy} onClick={onDelete}><Trash2 size={14} /></IconButton>
      </div>
    </div>
  );
}
