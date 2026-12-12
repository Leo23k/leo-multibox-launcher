import { Play, Square, Plus, Trash2, Pencil, RefreshCw } from "lucide-react";
import type { App } from "../../lib/types";
import { coverGradient, initials } from "../../lib/cover";
import { Button } from "../../components/Button";
import { useT } from "../../i18n";

function Chip({ label, value, tone = "text-white" }: { label: string; value: number; tone?: string }) {
  return (
    <div className="rounded-lg border border-white/10 bg-black/40 px-3 py-1.5 backdrop-blur-sm">
      <span className={`mr-1.5 text-base font-bold ${tone}`}>{value}</span>
      <span className="text-xs text-slate-300">{label}</span>
    </div>
  );
}

export function GameHero({
  app, total, running, busy, onPlay, onStop, onAddInstance, onRemoveGame, onEdit, onUpdateBase,
}: {
  app: App;
  total: number;
  running: number;
  busy: boolean;
  onPlay: () => void;
  onStop: () => void;
  onAddInstance: () => void;
  onRemoveGame: () => void;
  onEdit: () => void;
  onUpdateBase: () => void;
}) {
  const t = useT();
  return (
    <section className="relative h-72 shrink-0 overflow-hidden" style={{ background: coverGradient(app.name) }}>
      <div className="absolute -right-4 -top-10 select-none text-[220px] font-black leading-none text-white/10">{initials(app.name)}</div>
      {app.iconPath && (
        <img src={app.iconPath} alt="" draggable={false} className="absolute right-10 top-8 z-10 h-32 w-32 object-contain drop-shadow-2xl" />
      )}
      <div className="absolute inset-0 bg-gradient-to-t from-bg via-bg/60 to-black/20" />
      <div className="absolute inset-x-0 bottom-0 p-8">
        <div className="mb-1 text-xs font-medium uppercase tracking-widest text-accent-2">
          {app.category === "game" ? t("common.game") : t("common.app")}
        </div>
        <h1 className="mb-1 truncate text-4xl font-black tracking-tight">{app.name}</h1>
        <p className="mb-5 truncate font-mono text-xs text-slate-300" title={app.exePath}>{app.exePath}</p>
        <div className="flex flex-wrap items-center gap-3">
          <button
            onClick={onPlay}
            disabled={busy || total === 0}
            className="inline-flex h-12 items-center gap-2 rounded-lg bg-accent px-10 text-base font-bold tracking-wide text-white shadow-lg shadow-accent/30 transition hover:brightness-110 disabled:opacity-40"
          >
            <Play size={18} fill="currentColor" /> {t("hero.play")}
          </button>
          <Button className="h-12" icon={<Square size={14} />} disabled={busy || running === 0} onClick={onStop}>{t("hero.stop")}</Button>
          <Button className="h-12" icon={<Plus size={15} />} onClick={onAddInstance}>{t("hero.addInstance")}</Button>
          <div className="mx-1 h-8 w-px bg-white/10" />
          <Chip label={t("hero.instanceUnit")} value={total} />
          <Chip label={t("hero.runningUnit")} value={running} tone={running > 0 ? "text-success" : "text-white"} />
          <div className="flex-1" />
          <Button variant="ghost" size="sm" icon={<RefreshCw size={13} />} disabled={running > 0} onClick={onUpdateBase} title={t("hero.updateBaseHint")}>{t("hero.updateBase")}</Button>
          <Button variant="ghost" size="sm" icon={<Pencil size={13} />} onClick={onEdit}>{t("hero.editGame")}</Button>
          <Button variant="ghost" size="sm" icon={<Trash2 size={13} />} onClick={onRemoveGame}>{t("hero.removeGame")}</Button>
        </div>
      </div>
    </section>
  );
}
