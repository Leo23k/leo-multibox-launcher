import { useMemo, useState } from "react";
import { Loader2, RefreshCw, Search } from "lucide-react";
import { useQueryClient } from "@tanstack/react-query";
import { Modal, inputCls } from "../../components/Modal";
import { Button } from "../../components/Button";
import { GameCover } from "../../components/GameCover";
import { ipc, errMsg } from "../../lib/ipc";
import { useApps, useScanApps } from "../../lib/hooks";
import { toast } from "../../lib/toast";
import type { FoundApp } from "../../lib/types";
import { useT } from "../../i18n";

export function FindAppsDialog({ onClose }: { onClose: () => void }) {
  const t = useT();
  const qc = useQueryClient();
  const { data: existing = [] } = useApps();
  const scan = useScanApps();
  const [q, setQ] = useState("");
  const [source, setSource] = useState<string | null>(null);
  const [picked, setPicked] = useState<Set<string>>(new Set());
  const [adding, setAdding] = useState(false);

  const have = useMemo(() => new Set(existing.map((a) => a.exePath.toLowerCase())), [existing]);
  const found = scan.data ?? [];
  const sources = useMemo(() => [...new Set(found.map((f) => f.source))], [found]);
  const key = (f: FoundApp) => f.exe.toLowerCase();
  const rows = found.filter(
    (f) => (!source || f.source === source) && f.name.toLowerCase().includes(q.trim().toLowerCase()),
  );
  const selected = found.filter((f) => picked.has(key(f)) && !have.has(key(f)));
  const scanning = scan.isFetching;

  const toggle = (f: FoundApp) =>
    setPicked((p) => {
      const n = new Set(p);
      if (n.has(key(f))) n.delete(key(f)); else n.add(key(f));
      return n;
    });

  const addSelected = async () => {
    setAdding(true);
    let ok = 0;
    for (const f of selected) {
      try {
        await ipc.addApp({ name: f.name, exePath: f.exe, args: f.args ?? undefined, workDir: f.workDir ?? undefined });
        ok++;
      } catch (e) {
        toast.error(errMsg(e));
      }
    }
    await qc.invalidateQueries({ queryKey: ["apps"] });
    setAdding(false);
    if (ok > 0) toast.success(t("find.addedN", { n: ok }));
    onClose();
  };

  return (
    <Modal title={t("find.title")} onClose={onClose} wide>
      <div className="mb-3 flex gap-2">
        <div className="relative flex-1">
          <Search size={14} className="absolute left-3 top-1/2 -translate-y-1/2 text-muted" />
          <input className={`${inputCls} pl-8`} placeholder={t("find.search")} value={q} onChange={(e) => setQ(e.target.value)} />
        </div>
        <Button icon={<RefreshCw size={14} className={scanning ? "animate-spin" : ""} />} disabled={scanning} onClick={() => scan.refetch()}>
          {t("find.rescan")}
        </Button>
      </div>
      {sources.length > 0 && (
        <div className="mb-3 flex flex-wrap gap-1.5">
          {[null, ...sources].map((s) => (
            <button
              key={s ?? "all"}
              onClick={() => setSource(s)}
              className={`rounded-full border px-3 py-1 text-xs transition ${source === s ? "border-accent bg-accent/20 text-white" : "border-line text-muted hover:text-white"}`}
            >
              {s ?? t("find.all")}
            </button>
          ))}
        </div>
      )}
      <div className="max-h-[50vh] min-h-[200px] overflow-y-auto rounded-md border border-line">
        {scanning && found.length === 0 ? (
          <div className="flex h-48 flex-col items-center justify-center gap-3 text-sm text-muted">
            <Loader2 size={24} className="animate-spin text-accent" />
            {t("find.scanning")}
          </div>
        ) : scan.isError ? (
          <p className="p-6 text-center text-sm text-danger">{t("find.failed", { err: errMsg(scan.error) })}</p>
        ) : rows.length === 0 ? (
          <p className="p-6 text-center text-sm text-muted">{t("find.none")}</p>
        ) : (
          rows.map((f) => {
            const added = have.has(key(f));
            return (
              <label
                key={key(f)}
                className={`flex items-center gap-3 border-b border-line/50 px-3 py-2 last:border-0 ${added ? "opacity-50" : "cursor-pointer hover:bg-white/5"}`}
              >
                <input
                  type="checkbox"
                  disabled={added}
                  checked={added || picked.has(key(f))}
                  onChange={() => toggle(f)}
                  className="h-4 w-4 shrink-0 accent-[var(--color-accent,#6366f1)]"
                />
                <GameCover name={f.name} size={32} icon={f.icon} />
                <div className="min-w-0 flex-1">
                  <div className="flex items-center gap-2">
                    <span className="truncate text-sm text-slate-200">{f.name}</span>
                    <span className="shrink-0 rounded bg-surface-2 px-1.5 py-0.5 text-[10px] text-muted">{f.source}</span>
                    {added && <span className="shrink-0 text-[10px] text-success">{t("find.added")}</span>}
                  </div>
                  <div className="truncate text-[11px] text-muted" title={f.exe}>{f.exe}</div>
                </div>
              </label>
            );
          })
        )}
      </div>
      <div className="flex justify-end gap-2 pt-4">
        <Button onClick={onClose}>{t("common.cancel")}</Button>
        <Button variant="primary" disabled={selected.length === 0 || adding} onClick={addSelected}>
          {t("find.addN", { n: selected.length })}
        </Button>
      </div>
    </Modal>
  );
}
