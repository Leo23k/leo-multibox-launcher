import { useEffect, useMemo, useState } from "react";
import { AlertTriangle, Gamepad2, Plus, Boxes } from "lucide-react";
import { ipc } from "../../lib/ipc";
import { useAction, useApps, useBundledSandboxie, useInstances, useProfiles, useSandbox, useStatuses } from "../../lib/hooks";
import { useLiveStatuses } from "../../lib/metrics";
import { toast } from "../../lib/toast";
import { useNav } from "../../lib/nav";
import { Button } from "../../components/Button";
import { InstallSandboxieButton } from "../../components/InstallSandboxieButton";
import { GameList } from "./GameList";
import { GameHero } from "./GameHero";
import { InstanceCard } from "./InstanceCard";
import { AddGameDialog } from "./AddGameDialog";
import { CreateInstanceDialog } from "./CreateInstanceDialog";
import { EditInstanceDialog } from "./EditInstanceDialog";
import type { Instance, SandboxStatus } from "../../lib/types";

function Banner({ title, children }: { title: string; children: React.ReactNode }) {
  return (
    <div className="flex items-start gap-3 border-b border-warn/30 bg-warn/10 px-6 py-3 text-sm text-warn">
      <AlertTriangle size={18} className="mt-0.5 shrink-0" />
      <div>
        <p className="font-semibold">{title}</p>
        <div>{children}</div>
      </div>
    </div>
  );
}

function SandboxBanner({ sandbox }: { sandbox: SandboxStatus }) {
  const { data: bundled } = useBundledSandboxie();
  if (!sandbox.installed) {
    return (
      <Banner title="Chưa cài Sandboxie-Plus">
        {bundled ? (
          <>
            Các instance không thể chạy trong sandbox khi chưa có Sandboxie-Plus.
            <InstallSandboxieButton version={bundled} />
          </>
        ) : (
          <>
            Hãy tải và cài đặt Sandboxie-Plus từ sandboxie-plus.com, sau đó khởi động lại ứng dụng.
            Không có Sandboxie-Plus, các instance không thể chạy trong sandbox.
          </>
        )}
      </Banner>
    );
  }
  if (!sandbox.driverRunning || !sandbox.serviceRunning) {
    return (
      <Banner title="Sandboxie-Plus chưa chạy">
        Hãy mở Sandboxie-Plus một lần, hoặc khởi động lại máy tính, rồi thử lại.
      </Banner>
    );
  }
  return null;
}

export function LibraryPage() {
  const { data: apps = [] } = useApps();
  const { data: instances = [] } = useInstances();
  const { data: profiles = [] } = useProfiles();
  const { data: fallback = [] } = useStatuses();
  const statusMap = useLiveStatuses(fallback);
  const { data: sandbox } = useSandbox();
  const { selectedAppId, selectApp } = useNav();
  const [addGame, setAddGame] = useState(false);
  const [addInst, setAddInst] = useState(false);
  const [editGame, setEditGame] = useState(false);
  const [editInst, setEditInst] = useState<Instance | null>(null);

  const launch = useAction(ipc.launchInstance);
  const stop = useAction(ipc.stopInstance);
  const removeInst = useAction(ipc.removeInstance, "Đã xóa instance");
  const focus = useAction(ipc.focusInstance);
  const removeApp = useAction(ipc.removeApp, "Đã xóa game");

  const runningByApp = useMemo(() => {
    const m = new Map<number, number>();
    for (const i of instances) if (statusMap.get(i.id)?.running) m.set(i.appId, (m.get(i.appId) ?? 0) + 1);
    return m;
  }, [instances, statusMap]);

  useEffect(() => {
    if (apps.length > 0 && !apps.some((a) => a.id === selectedAppId)) selectApp(apps[0].id);
  }, [apps, selectedAppId, selectApp]);

  const app = apps.find((a) => a.id === selectedAppId);
  const appInstances = instances.filter((i) => i.appId === app?.id);
  const runningCount = appInstances.filter((i) => statusMap.get(i.id)?.running).length;
  const busy = launch.isPending || stop.isPending || removeInst.isPending;

  const runAll = useAction(async (ids: number[]) => {
    const results = await Promise.allSettled(ids.map((id) => ipc.launchInstance(id)));
    const errs = results.flatMap((r) => (r.status === "rejected" ? [String(r.reason)] : []));
    errs.forEach((e) => toast.error(e));
    return errs.length;
  });
  const stopAllOfApp = useAction(async (ids: number[]) => {
    const results = await Promise.allSettled(ids.map((id) => ipc.stopInstance(id)));
    results.forEach((r) => r.status === "rejected" && toast.error(String(r.reason)));
  });

  const onPlay = () => runAll.mutate(appInstances.filter((i) => !statusMap.get(i.id)?.running).map((i) => i.id));
  const onStop = () => stopAllOfApp.mutate(appInstances.filter((i) => statusMap.get(i.id)?.running).map((i) => i.id));
  const heroBusy = runAll.isPending || stopAllOfApp.isPending;

  return (
    <div className="flex h-full">
      <GameList apps={apps} selectedId={app?.id ?? null} runningByApp={runningByApp} onSelect={selectApp} onAdd={() => setAddGame(true)} />
      <div className="min-w-0 flex-1 overflow-y-auto">
        {sandbox && <SandboxBanner sandbox={sandbox} />}
        {!app ? (
          <div className="flex h-full min-h-[420px] flex-col items-center justify-center text-center">
            <Gamepad2 size={56} className="mb-4 text-accent/70" />
            <h2 className="mb-1 text-xl font-bold">Thư viện trống</h2>
            <p className="mb-5 max-w-sm text-muted">Thêm game hoặc ứng dụng đầu tiên để chạy nhiều bản cùng lúc trong sandbox.</p>
            <Button variant="primary" icon={<Plus size={15} />} onClick={() => setAddGame(true)}>Thêm game</Button>
          </div>
        ) : (
          <>
            <GameHero
              app={app}
              total={appInstances.length}
              running={runningCount}
              busy={heroBusy}
              onPlay={onPlay}
              onStop={onStop}
              onAddInstance={() => setAddInst(true)}
              onEdit={() => setEditGame(true)}
              onRemoveGame={() => {
                if (window.confirm(`Xóa "${app.name}" khỏi thư viện?`)) removeApp.mutate(app.id);
              }}
            />
            <div className="p-8">
              <h2 className="mb-4 text-sm font-semibold uppercase tracking-wider text-muted">Instance</h2>
              {appInstances.length === 0 ? (
                <div className="flex flex-col items-center rounded-xl border border-dashed border-line py-14 text-center">
                  <Boxes size={36} className="mb-3 text-muted/60" />
                  <p className="mb-4 text-muted">Chưa có instance nào cho game này.</p>
                  <Button variant="primary" icon={<Plus size={15} />} onClick={() => setAddInst(true)}>Tạo instance</Button>
                </div>
              ) : (
                <div className="grid grid-cols-[repeat(auto-fill,minmax(230px,1fr))] gap-4">
                  {appInstances.map((i) => {
                    const st = statusMap.get(i.id);
                    return (
                      <InstanceCard
                        key={i.id}
                        instance={i}
                        profile={profiles.find((p) => p.id === i.profileId)}
                        running={st?.running ?? false}
                        pids={st?.pids ?? []}
                        busy={busy}
                        onPlay={() => launch.mutate(i.id)}
                        onStop={() => stop.mutate(i.id)}
                        onFocus={() => focus.mutate(i.id)}
                        onEdit={() => setEditInst(i)}
                        onDelete={() => {
                          if (window.confirm(`Xóa instance "${i.displayName}"?`)) removeInst.mutate(i.id);
                        }}
                      />
                    );
                  })}
                </div>
              )}
            </div>
          </>
        )}
      </div>
      {addGame && <AddGameDialog onClose={() => setAddGame(false)} />}
      {editGame && app && <AddGameDialog app={app} onClose={() => setEditGame(false)} />}
      {editInst && <EditInstanceDialog instance={editInst} onClose={() => setEditInst(null)} />}
      {addInst && app && <CreateInstanceDialog appId={app.id} onClose={() => setAddInst(false)} />}
    </div>
  );
}
