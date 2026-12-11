import { getCurrentWindow } from "@tauri-apps/api/window";
import { Minus, Square, X, Play, Square as StopIcon, Layers } from "lucide-react";
import { ipc } from "../lib/ipc";
import { useAction } from "../lib/hooks";
import { toast } from "../lib/toast";
import { Button } from "./Button";
import { useMetrics } from "../lib/metrics";
import { useT } from "../i18n";

const winBtn = "inline-flex h-full w-11 items-center justify-center text-muted transition hover:bg-white/10 hover:text-white";

export function TitleBar() {
  const t = useT();
  const launchAll = useAction(ipc.launchAll, (errs) => {
    errs.forEach((e) => toast.error(e));
    return errs.length === 0 ? t("titlebar.launchedAll") : undefined;
  });
  const stopAll = useAction(ipc.stopAll, t("titlebar.stoppedAll"));
  const win = () => getCurrentWindow();
  const latest = useMetrics((s) => s.latest);
  const live = latest?.instances.filter((i) => i.running) ?? [];
  const cpu = live.reduce((a, i) => a + i.cpu, 0);
  const mem = live.reduce((a, i) => a + i.memMb, 0);

  return (
    <header data-tauri-drag-region className="flex h-11 shrink-0 items-center border-b border-line bg-surface pl-3">
      <div data-tauri-drag-region className="flex items-center gap-2">
        <div className="flex h-6 w-6 items-center justify-center rounded-md bg-accent text-white"><Layers size={14} /></div>
        <span data-tauri-drag-region className="text-xs font-bold tracking-[0.18em]">LEO MULTIBOX</span>
      </div>
      <div data-tauri-drag-region className="flex-1" />
      {latest && (
        <div data-tauri-drag-region className="mr-4 flex items-center gap-3 font-mono text-[11px] text-muted" title={t("titlebar.totals")}>
          <span>CPU <span className="text-slate-200">{cpu.toFixed(1)}%</span></span>
          <span>RAM <span className="text-slate-200">{Math.round(mem)} MB</span></span>
        </div>
      )}
      <div className="mr-3 flex items-center gap-2">
        <Button size="sm" variant="success" icon={<Play size={13} />} disabled={launchAll.isPending} onClick={() => launchAll.mutate(undefined)}>
          {t("titlebar.launchAll")}
        </Button>
        <Button size="sm" variant="danger" icon={<StopIcon size={12} />} disabled={stopAll.isPending} onClick={() => stopAll.mutate(undefined)}>
          {t("titlebar.stopAll")}
        </Button>
      </div>
      <div className="flex h-full">
        <button className={winBtn} aria-label={t("titlebar.minimize")} onClick={() => win().minimize()}><Minus size={14} /></button>
        <button className={winBtn} aria-label={t("titlebar.maximize")} onClick={() => win().toggleMaximize()}><Square size={11} /></button>
        <button className={`${winBtn} hover:!bg-danger`} aria-label={t("common.close")} onClick={() => win().close()}><X size={15} /></button>
      </div>
    </header>
  );
}
