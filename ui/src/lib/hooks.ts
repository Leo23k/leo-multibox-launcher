import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { ipc, errMsg } from "./ipc";
import { toast } from "./toast";

export const useSandbox = () => useQuery({ queryKey: ["sandbox"], queryFn: ipc.sandboxStatus });
export const useBundledSandboxie = () =>
  useQuery({ queryKey: ["bundledSandboxie"], queryFn: ipc.bundledSandboxie });
export const useApps = () => useQuery({ queryKey: ["apps"], queryFn: ipc.listApps });
export const useProfiles = () => useQuery({ queryKey: ["profiles"], queryFn: ipc.listProfiles });
export const useInstances = () => useQuery({ queryKey: ["instances"], queryFn: ipc.listInstances });
export const useSettings = () => useQuery({ queryKey: ["settings"], queryFn: ipc.getSettings });
/** Initial fallback only; live state comes from the metrics store. */
export const useStatuses = () => useQuery({ queryKey: ["statuses"], queryFn: ipc.instanceStatuses });

/** Mutation that toasts errors and invalidates every query afterwards. */
export function useAction<V, R = unknown>(fn: (v: V) => Promise<R>, successMsg?: string | ((r: R) => string | undefined)) {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: fn,
    onSuccess: (r) => {
      const m = typeof successMsg === "function" ? successMsg(r) : successMsg;
      if (m) toast.success(m);
    },
    onError: (e) => toast.error(errMsg(e)),
    onSettled: () => qc.invalidateQueries(),
  });
}
