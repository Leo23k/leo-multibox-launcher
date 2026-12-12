import { useEffect, useMemo, useState } from "react";
import { AlertTriangle, Gamepad2, Plus, Boxes, Search, Download } from "lucide-react";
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
import { FindAppsDialog } from "./FindAppsDialog";
import { useAppDrop } from "./useAppDrop";
import { AddGameDialog, type GamePrefill } from "./AddGameDialog";
import { CreateInstanceDialog } from "./CreateInstanceDialog";
import { CloneInstanceDialog } from "./CloneInstanceDialog";
import { EditInstanceDialog } from "./EditInstanceDialog";
import type { Instance, SandboxStatus } from "../../lib/types";
import { useT } from "../../i18n";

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
  const t = useT();
  const { data: bundled } = useBundledSandboxie();
  if (!sandbox.installed) {
    return (
      <Banner title={t("library.bannerNotInstalled")}>
        {bundled ? (
          <>
            {t("library.bannerNoSandbox")}
            <InstallSandboxieButton version={bundled} />
          </>
        ) : (
          <>
            {t("library.bannerDownload")}
          </>
        )}
      </Banner>
    );
  }
  if (!sandbox.driverRunning || !sandbox.serviceRunning) {
    return (
      <Banner title={t("library.bannerNotRunning")}>
        {t("library.bannerNotRunningBody")}
      </Banner>
    );
  }
  return null;
}

export function LibraryPage() {
  const t = useT();
  const { data: apps = [] } = useApps();
  const { data: instances = [] } = useInstances();
  const { data: profiles = [] } = useProfiles();
  const { data: fallback = [] } = useStatuses();
  const statusMap = useLiveStatuses(fallback);
  const { data: sandbox } = useSandbox();
  const { selectedAppId, selectApp } = useNav();
  const [addGame, setAddGame] = useState(false);
  const [find, setFind] = useState(false);
  const [prefill, setPrefill] = useState<GamePrefill | null>(null);
  const dropping = useAppDrop(apps, (f) => { setAddGame(true); setPrefill({ name: f.name, exePath: f.exe, args: f.args, workDir: f.workDir }); });
  const [addInst, setAddInst] = useState(false);
  const [editGame, setEditGame] = useState(false);
  const [editInst, setEditInst] = useState<Instance | null>(null);
  const [cloneInst, setCloneInst] = useState<Instance | null>(null);

  const launch = useAction(ipc.launchInstance);
  const stop = useAction(ipc.stopInstance);
  const removeInst = useAction(ipc.removeInstance, t("library.removedInstance"));
  const focus = useAction(ipc.focusInstance);
  const removeApp = useAction(ipc.removeApp, t("library.removedGame"));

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
      <GameList apps={apps} selectedId={app?.id ?? null} runningByApp={runningByApp} onSelect={selectApp} onAdd={() => setAddGame(true)} onFind={() => setFind(true)} />
      <div className="min-w-0 flex-1 overflow-y-auto">
        {sandbox && <SandboxBanner sandbox={sandbox} />}
        {!app ? (
          <div className="flex h-full min-h-[420px] flex-col items-center justify-center text-center">
            <Gamepad2 size={56} className="mb-4 text-accent/70" />
            <h2 className="mb-1 text-xl font-bold">{t("library.emptyTitle")}</h2>
            <p className="mb-5 max-w-sm text-muted">{t("library.emptyBody")}</p>
            <Button variant="primary" icon={<Plus size={15} />} onClick={() => setAddGame(true)}>{t("library.addGame")}</Button>
            <Button className="mt-2" icon={<Search size={15} />} onClick={() => setFind(true)}>{t("find.button")}</Button>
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
              onUpdateBase={() => ipc.updateBaseGame(app.id).then(() => toast.info(t("hero.updateBaseStarted"))).catch((e) => toast.error(String(e)))}
              onRemoveGame={() => {
                if (window.confirm(t("library.confirmRemoveGame", { name: app.name }))) removeApp.mutate(app.id);
              }}
            />
            <div className="p-8">
              <h2 className="mb-4 text-sm font-semibold uppercase tracking-wider text-muted">{t("library.instances")}</h2>
              {appInstances.length === 0 ? (
                <div className="flex flex-col items-center rounded-xl border border-dashed border-line py-14 text-center">
                  <Boxes size={36} className="mb-3 text-muted/60" />
                  <p className="mb-4 text-muted">{t("library.noInstances")}</p>
                  <Button variant="primary" icon={<Plus size={15} />} onClick={() => setAddInst(true)}>{t("library.createInstance")}</Button>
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
                        onClone={() => setCloneInst(i)}
                        onDelete={() => {
                          if (window.confirm(t("library.confirmRemoveInstance", { name: i.displayName }))) removeInst.mutate(i.id);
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
      {dropping && (
        <div className="pointer-events-none fixed inset-0 z-50 flex items-center justify-center bg-black/70">
          <div className="flex flex-col items-center gap-3 rounded-2xl border-2 border-dashed border-accent px-16 py-12 text-lg font-semibold text-white">
            <Download size={40} className="text-accent" />
            {t("drop.overlay")}
          </div>
        </div>
      )}
      {find && <FindAppsDialog onClose={() => setFind(false)} />}
      {addGame && (
        <AddGameDialog
          key={prefill?.exePath ?? "new"}
          prefill={prefill ?? undefined}
          onClose={() => { setAddGame(false); setPrefill(null); }}
          onFind={() => { setAddGame(false); setPrefill(null); setFind(true); }}
        />
      )}
      {editGame && app && <AddGameDialog app={app} onClose={() => setEditGame(false)} />}
      {editInst && <EditInstanceDialog instance={editInst} onClose={() => setEditInst(null)} />}
      {cloneInst && <CloneInstanceDialog instance={cloneInst} onClose={() => setCloneInst(null)} />}
      {addInst && app && <CreateInstanceDialog appId={app.id} hasInstances={appInstances.length > 0} onClose={() => setAddInst(false)} />}
    </div>
  );
}
