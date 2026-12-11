import { create } from "zustand";
import { listen } from "@tauri-apps/api/event";
import type { MetricsSnapshot } from "./types";

const HISTORY = 60;
export interface Series { cpu: number[]; mem: number[] }

interface MetricsState {
  latest: MetricsSnapshot | null;
  history: Record<number, Series>;
  system: Series;
  push: (m: MetricsSnapshot) => void;
}

const append = (a: number[], v: number) => (a.length >= HISTORY ? [...a.slice(1), v] : [...a, v]);

export const useMetrics = create<MetricsState>((set) => ({
  latest: null,
  history: {},
  system: { cpu: [], mem: [] },
  push: (m) =>
    set((s) => {
      const history: Record<number, Series> = {};
      for (const i of m.instances) {
        const prev = s.history[i.instanceId] ?? { cpu: [], mem: [] };
        history[i.instanceId] = { cpu: append(prev.cpu, i.cpu), mem: append(prev.mem, i.memMb) };
      }
      return {
        latest: m,
        history,
        system: { cpu: append(s.system.cpu, m.systemCpu), mem: append(s.system.mem, m.systemMemUsedMb) },
      };
    }),
}));

/** Subscribe once at app start; returns an unsubscribe fn. */
export function startMetrics(): () => void {
  let un: (() => void) | undefined;
  let dead = false;
  listen<MetricsSnapshot>("metrics", (e) => useMetrics.getState().push(e.payload)).then((u) => {
    if (dead) u(); else un = u;
  });
  return () => { dead = true; un?.(); };
}

export function useInstanceMetric(id: number) {
  return useMetrics((s) => s.latest?.instances.find((i) => i.instanceId === id));
}

/** Running state per instance: metrics store, falling back to the initial status query. */
export function useLiveStatuses(fallback: { instanceId: number; running: boolean; pids: number[] }[] = []) {
  const latest = useMetrics((s) => s.latest);
  const list = latest ? latest.instances : fallback;
  return new Map(list.map((s) => [s.instanceId, s]));
}
