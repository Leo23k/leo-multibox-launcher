import { useEffect } from "react";
import { listen } from "@tauri-apps/api/event";
import { useQueryClient } from "@tanstack/react-query";
import { TitleBar } from "./components/TitleBar";
import { Sidebar } from "./components/Sidebar";
import { Toasts } from "./components/Toasts";
import { UpdateBanner } from "./components/UpdateBanner";
import { useNav } from "./lib/nav";
import { tr } from "./i18n";
import { useLangSync } from "./lib/hooks";
import { startMetrics } from "./lib/metrics";
import { toast } from "./lib/toast";
import { fmtBytes } from "./lib/format";
import type { Instance } from "./lib/types";
import { LibraryPage } from "./features/library/LibraryPage";
import { ProfilesPage } from "./features/profiles/ProfilesPage";
import { MonitorPage } from "./features/monitor/MonitorPage";
import { WindowsPage } from "./features/windows/WindowsPage";
import { SettingsPage } from "./features/settings/SettingsPage";

export function App() {
  const page = useNav((s) => s.page);
  const qc = useQueryClient();
  useLangSync();

  useEffect(() => startMetrics(), []);
  useEffect(() => {
    let un: (() => void) | undefined;
    let dead = false;
    listen<{ instanceId: number; restarted: boolean }>("instance-exited", (e) => {
      const inst = qc.getQueryData<Instance[]>(["instances"])?.find((i) => i.id === e.payload.instanceId);
      const name = inst?.displayName ?? tr("app.instanceFallback", { id: e.payload.instanceId });
      if (e.payload.restarted) toast.info(tr("app.exitedRestarting", { name }));
      else toast.info(tr("app.exited", { name }));
      qc.invalidateQueries({ queryKey: ["statuses"] });
    }).then((u) => { if (dead) u(); else un = u; });
    let un2: (() => void) | undefined;
    listen<{ appId: number; files: number; bytes: number; failed: number }>("base-synced", (e) => {
      if (e.payload.files > 0) toast.success(tr("sync.done", { size: fmtBytes(e.payload.bytes) }));
      if (e.payload.failed > 0) toast.error(tr("sync.failed", { count: e.payload.failed }));
    }).then((u) => { if (dead) u(); else un2 = u; });
    return () => { dead = true; un?.(); un2?.(); };
  }, [qc]);

  return (
    <div className="flex h-full flex-col bg-bg">
      <TitleBar />
      <UpdateBanner />
      <div className="flex min-h-0 flex-1">
        <Sidebar />
        <main className="min-w-0 flex-1">
          {page === "library" && <LibraryPage />}
          {page === "profiles" && <ProfilesPage />}
          {page === "monitor" && <MonitorPage />}
          {page === "windows" && <WindowsPage />}
          {page === "settings" && <SettingsPage />}
        </main>
      </div>
      <Toasts />
    </div>
  );
}
