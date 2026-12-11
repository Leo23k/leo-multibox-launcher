import { useMemo } from "react";
import { Activity } from "lucide-react";
import { ipc } from "../../lib/ipc";
import { useAction, useInstances, useProfiles } from "../../lib/hooks";
import { useMetrics } from "../../lib/metrics";
import { Sparkline } from "../../components/Sparkline";

function StatCard({ label, value, sub, data, max, color }: {
  label: string; value: string; sub?: string; data?: number[]; max?: number; color?: string;
}) {
  return (
    <div className="rounded-xl border border-line bg-surface p-4">
      <div className="mb-1 text-xs text-muted">{label}</div>
      <div className="flex items-end justify-between gap-2">
        <div>
          <div className="text-2xl font-bold">{value}</div>
          {sub && <div className="font-mono text-[11px] text-muted">{sub}</div>}
        </div>
        {data && <Sparkline data={data} max={max} color={color} width={110} height={30} />}
      </div>
    </div>
  );
}

export function MonitorPage() {
  const latest = useMetrics((s) => s.latest);
  const history = useMetrics((s) => s.history);
  const system = useMetrics((s) => s.system);
  const { data: instances = [] } = useInstances();
  const { data: profiles = [] } = useProfiles();
  const lowPrio = useAction(ipc.setLowPriority);

  const rows = useMemo(() => {
    const metrics = new Map((latest?.instances ?? []).map((m) => [m.instanceId, m]));
    return instances
      .map((i) => ({ inst: i, m: metrics.get(i.id) }))
      .sort((a, b) => (b.m?.cpu ?? 0) - (a.m?.cpu ?? 0));
  }, [instances, latest]);

  return (
    <div className="h-full overflow-y-auto p-8">
      <h1 className="mb-6 text-2xl font-bold">Giám sát</h1>
      {!latest ? (
        <p className="text-muted">Đang chờ dữ liệu…</p>
      ) : (
        <div className="mb-6 grid grid-cols-1 gap-4 md:grid-cols-3">
          <StatCard label="CPU hệ thống" value={`${latest.systemCpu.toFixed(1)}%`} data={system.cpu} max={100} />
          <StatCard
            label="RAM hệ thống"
            value={`${Math.round(latest.systemMemUsedMb)} MB`}
            sub={`/ ${Math.round(latest.systemMemTotalMb)} MB`}
            data={system.mem}
            max={latest.systemMemTotalMb}
            color="var(--color-accent)"
          />
          <StatCard label="RAM launcher" value={`${Math.round(latest.launcherMemMb)} MB`} />
        </div>
      )}
      <div className="overflow-hidden rounded-xl border border-line bg-surface">
        <table className="w-full text-left text-sm">
          <thead className="border-b border-line text-xs text-muted">
            <tr>
              <th className="px-4 py-2.5 font-medium">Instance</th>
              <th className="px-3 py-2.5 font-medium">Hồ sơ</th>
              <th className="px-3 py-2.5 font-medium">Trạng thái</th>
              <th className="px-3 py-2.5 font-medium">PID</th>
              <th className="px-3 py-2.5 text-right font-medium">CPU</th>
              <th className="px-3 py-2.5 text-right font-medium">RAM</th>
              <th className="px-3 py-2.5 font-medium">Biểu đồ</th>
              <th className="px-3 py-2.5 font-medium">Ưu tiên thấp</th>
            </tr>
          </thead>
          <tbody>
            {rows.length === 0 && (
              <tr>
                <td colSpan={8} className="py-12 text-center text-muted">
                  <Activity size={28} className="mx-auto mb-2 opacity-60" />Chưa có instance nào.
                </td>
              </tr>
            )}
            {rows.map(({ inst, m }) => {
              const profile = profiles.find((p) => p.id === inst.profileId);
              const running = m?.running ?? false;
              const h = history[inst.id];
              return (
                <tr key={inst.id} className="border-b border-line last:border-0">
                  <td className="max-w-[200px] truncate px-4 py-2.5 font-medium">{inst.displayName}</td>
                  <td className="px-3 py-2.5">
                    {profile ? (
                      <span className="inline-flex items-center gap-1.5 rounded-full bg-surface-2 px-2 py-0.5 text-[11px]">
                        <span className="h-2 w-2 rounded-full" style={{ background: profile.color }} />{profile.name}
                      </span>
                    ) : <span className="text-muted">—</span>}
                  </td>
                  <td className="px-3 py-2.5">
                    <span className={`inline-flex items-center gap-1.5 text-xs ${running ? "text-success" : "text-muted"}`}>
                      <span className={`h-2 w-2 rounded-full ${running ? "bg-success" : "bg-muted/50"}`} />
                      {running ? "Đang chạy" : "Đã dừng"}
                    </span>
                  </td>
                  <td className="px-3 py-2.5 font-mono text-xs">{m?.pids.length ?? 0}</td>
                  <td className="px-3 py-2.5 text-right font-mono text-xs">{running && m ? `${m.cpu.toFixed(1)}%` : "—"}</td>
                  <td className="px-3 py-2.5 text-right font-mono text-xs">{running && m ? `${Math.round(m.memMb)} MB` : "—"}</td>
                  <td className="px-3 py-2.5">{running && <Sparkline data={h?.cpu ?? []} max={Math.max(10, ...(h?.cpu ?? []))} />}</td>
                  <td className="px-3 py-2.5">
                    <input
                      type="checkbox"
                      disabled={!running || lowPrio.isPending}
                      title="Ưu tiên thấp"
                      onChange={(e) => lowPrio.mutate({ id: inst.id, enabled: e.target.checked })}
                    />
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
