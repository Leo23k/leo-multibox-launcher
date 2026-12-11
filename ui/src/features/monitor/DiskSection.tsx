import { useState } from "react";
import { HardDrive, RefreshCw, Trash2 } from "lucide-react";
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { ipc, errMsg } from "../../lib/ipc";
import { toast } from "../../lib/toast";
import { useInstances } from "../../lib/hooks";
import { useLiveStatuses } from "../../lib/metrics";
import { fmtBytes } from "../../lib/format";
import { Button, IconButton } from "../../components/Button";
import { useT } from "../../i18n";

export function DiskSection() {
  const t = useT();
  const qc = useQueryClient();
  const { data: instances = [] } = useInstances();
  const statusMap = useLiveStatuses();
  const { data: usage = [], isFetching, error } = useQuery({
    queryKey: ["diskUsage"],
    queryFn: ipc.instanceDiskUsage,
    refetchInterval: 30_000,
    refetchOnWindowFocus: false,
    staleTime: 30_000,
  });
  const [cleaning, setCleaning] = useState<Set<number>>(new Set());
  const [cleaningAll, setCleaningAll] = useState(false);
  const usageMap = new Map(usage.map((u) => [u.instanceId, u]));
  const refresh = () => qc.invalidateQueries({ queryKey: ["diskUsage"] });
  const isRunning = (id: number) => statusMap.get(id)?.running ?? false;

  const cleanOne = async (id: number): Promise<number> => {
    setCleaning((s) => new Set(s).add(id));
    try {
      return await ipc.cleanInstance({ id });
    } finally {
      setCleaning((s) => { const n = new Set(s); n.delete(id); return n; });
    }
  };

  const onClean = async (id: number) => {
    try {
      toast.success(t("disk.freed", { size: fmtBytes(await cleanOne(id)) }));
    } catch (e) {
      toast.error(errMsg(e));
    }
    refresh();
  };

  const onCleanAll = async () => {
    setCleaningAll(true);
    let total = 0;
    for (const i of instances) {
      if (isRunning(i.id)) continue;
      try { total += await cleanOne(i.id); } catch (e) { toast.error(`${i.displayName}: ${errMsg(e)}`); }
    }
    setCleaningAll(false);
    toast.success(t("disk.freed", { size: fmtBytes(total) }));
    refresh();
  };

  const totalBytes = usage.reduce((a, u) => a + u.bytes, 0);
  const totalJunk = usage.reduce((a, u) => a + u.junkBytes, 0);

  return (
    <div className="mt-8">
      <div className="mb-3 flex items-center gap-3">
        <h2 className="text-lg font-semibold">{t("disk.title")}</h2>
        <span className="font-mono text-xs text-muted">
          {fmtBytes(totalBytes)} · {t("disk.junk", { size: fmtBytes(totalJunk) })}
        </span>
        <div className="flex-1" />
        <IconButton title={t("common.refresh")} variant="subtle" disabled={isFetching} onClick={refresh}>
          <RefreshCw size={14} className={isFetching ? "animate-spin" : ""} />
        </IconButton>
        <Button size="sm" icon={<Trash2 size={13} />} disabled={cleaningAll || instances.length === 0} onClick={onCleanAll}>
          {cleaningAll ? t("disk.cleaning") : t("disk.cleanAll")}
        </Button>
      </div>
      {error != null && <p className="mb-2 text-sm text-danger">{errMsg(error)}</p>}
      <div className="overflow-hidden rounded-xl border border-line bg-surface">
        <table className="w-full text-left text-sm">
          <thead className="border-b border-line text-xs text-muted">
            <tr>
              <th className="px-4 py-2.5 font-medium">{t("monitor.colInstance")}</th>
              <th className="px-3 py-2.5 text-right font-medium">{t("disk.colTotal")}</th>
              <th className="px-3 py-2.5 text-right font-medium">{t("disk.colJunk")}</th>
              <th className="px-3 py-2.5 text-right font-medium" />
            </tr>
          </thead>
          <tbody>
            {instances.length === 0 && (
              <tr>
                <td colSpan={4} className="py-10 text-center text-muted">
                  <HardDrive size={26} className="mx-auto mb-2 opacity-60" />{t("monitor.empty")}
                </td>
              </tr>
            )}
            {instances.map((i) => {
              const u = usageMap.get(i.id);
              const running = isRunning(i.id);
              return (
                <tr key={i.id} className="border-b border-line last:border-0">
                  <td className="max-w-[240px] truncate px-4 py-2.5 font-medium">{i.displayName}</td>
                  <td className="px-3 py-2.5 text-right font-mono text-xs">{u ? fmtBytes(u.bytes) : "…"}</td>
                  <td className="px-3 py-2.5 text-right font-mono text-xs">{u ? fmtBytes(u.junkBytes) : "…"}</td>
                  <td className="px-3 py-2.5 text-right">
                    <Button
                      size="sm"
                      disabled={running || cleaning.has(i.id) || cleaningAll}
                      title={running ? t("disk.stopFirst") : t("disk.clean")}
                      onClick={() => onClean(i.id)}
                    >
                      {cleaning.has(i.id) ? t("disk.cleaning") : t("disk.clean")}
                    </Button>
                  </td>
                </tr>
              );
            })}
          </tbody>
        </table>
      </div>
    </div>
  );
}
