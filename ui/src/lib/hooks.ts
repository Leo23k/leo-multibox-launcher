import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { ipc, errMsg } from "./ipc";
import { toast } from "./toast";
import { useLang, isLang } from "../i18n";
import { useEffect } from "react";

export const useSandbox = () => useQuery({ queryKey: ["sandbox"], queryFn: ipc.sandboxStatus });
export const useBundledSandboxie = () =>
  useQuery({ queryKey: ["bundledSandboxie"], queryFn: ipc.bundledSandboxie });
export const useApps = () => useQuery({ queryKey: ["apps"], queryFn: ipc.listApps });
export const useScanApps = (enabled = true) =>
  useQuery({ queryKey: ["scanApps"], queryFn: ipc.scanApps, staleTime: Infinity, gcTime: Infinity, enabled, refetchOnWindowFocus: false, retry: false });
export const useProfiles = () => useQuery({ queryKey: ["profiles"], queryFn: ipc.listProfiles });
export const useInstances = () => useQuery({ queryKey: ["instances"], queryFn: ipc.listInstances });
export const useSettings = () => useQuery({ queryKey: ["settings"], queryFn: ipc.getSettings });
/** Keeps the UI language store in sync with the backend setting once loaded. */
export function useLangSync() {
  const { data } = useSettings();
  const setLang = useLang((s) => s.setLang);
  useEffect(() => {
    if (data && isLang(data.language)) setLang(data.language);
  }, [data, setLang]);
}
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
