import { useEffect, useState } from "react";
import { CheckCircle2, XCircle, FolderOpen } from "lucide-react";
import { open } from "@tauri-apps/plugin-dialog";
import { ipc, errMsg } from "../../lib/ipc";
import { toast } from "../../lib/toast";
import { useAction, useBundledSandboxie, useSandbox, useSettings } from "../../lib/hooks";
import { InstallSandboxieButton } from "../../components/InstallSandboxieButton";
import { Button } from "../../components/Button";
import { inputCls } from "../../components/Modal";
import type { Settings } from "../../lib/types";
import { getVersion } from "@tauri-apps/api/app";
import { useLang, useT, isLang } from "../../i18n";

function Switch({ checked, onChange, label }: { checked: boolean; onChange: (v: boolean) => void; label: string }) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      aria-label={label}
      onClick={() => onChange(!checked)}
      className={`relative h-5 w-9 shrink-0 rounded-full transition ${checked ? "bg-accent" : "bg-surface-2 border border-line"}`}
    >
      <span className={`absolute top-0.5 h-4 w-4 rounded-full bg-white transition-all ${checked ? "left-[18px]" : "left-0.5"}`} />
    </button>
  );
}

function SettingsForm() {
  const t = useT();
  const setLang = useLang((s) => s.setLang);
  const { data } = useSettings();
  const [form, setForm] = useState<Settings | null>(null);
  useEffect(() => { if (data) setForm(data); }, [data]);
  const save = useAction(ipc.updateSettings, t("settings.saved"));
  const openLogs = useAction(ipc.openLogDir);
  if (!form) return null;

  const pick = async () => {
    try {
      const p = await open({ directory: true, multiple: false });
      if (typeof p === "string") setForm({ ...form, sandboxieDir: p });
    } catch (e) {
      toast.error(errMsg(e));
    }
  };

  return (
    <>
    <section className="rounded-xl border border-line bg-surface p-5">
      <h2 className="mb-3 font-semibold">{t("settings.general")}</h2>
      <div className="mb-4">
        <span className="mb-1.5 block text-xs font-medium text-muted">{t("settings.language")}</span>
        <select
          className={`${inputCls} w-48`}
          value={form.language}
          onChange={(e) => {
            const v = e.target.value;
            if (!isLang(v)) return;
            setLang(v);
            setForm({ ...form, language: v });
            save.mutate({ ...(data ?? form), language: v });
          }}
        >
          <option value="en">English</option>
          <option value="vi">Tiếng Việt</option>
        </select>
      </div>
      <div className="mb-4">
        <span className="mb-1.5 block text-xs font-medium text-muted">{t("settings.launchDelay")}</span>
        <input
          type="number" min={0} max={10000} step={100} className={`${inputCls} w-40`}
          value={form.launchDelayMs}
          onChange={(e) => setForm({ ...form, launchDelayMs: Math.min(10000, Math.max(0, Number(e.target.value) || 0)) })}
        />
      </div>
      <div className="mb-4 flex items-center justify-between">
        <span>{t("settings.minimizeToTray")}</span>
        <Switch label={t("settings.minimizeToTray")} checked={form.minimizeToTray} onChange={(v) => setForm({ ...form, minimizeToTray: v })} />
      </div>
      <div className="mb-4 flex items-center justify-between">
        <span>{t("settings.autostart")}</span>
        <Switch label={t("settings.autostart")} checked={form.autostart} onChange={(v) => setForm({ ...form, autostart: v })} />
      </div>
      <div>
        <span className="mb-1.5 block text-xs font-medium text-muted">{t("settings.sandboxieDir")}</span>
        <div className="flex gap-2">
          <input
            className={inputCls} value={form.sandboxieDir ?? ""} placeholder={t("settings.auto")}
            onChange={(e) => setForm({ ...form, sandboxieDir: e.target.value.trim() || null })}
          />
          <Button type="button" icon={<FolderOpen size={14} />} onClick={pick}>{t("common.browse")}</Button>
        </div>
      </div>
    </section>
      <section className="rounded-xl border border-line bg-surface p-5">
        <h2 className="mb-1 font-semibold">{t("settings.ecoTitle")}</h2>
        <p className="mb-4 text-xs text-muted">
          {t("settings.ecoDesc")}
        </p>
        <div className="mb-4 flex items-center justify-between">
          <span>{t("settings.ecoEnable")}</span>
          <Switch label={t("settings.ecoEnable")} checked={form.ecoEnabled} onChange={(v) => setForm({ ...form, ecoEnabled: v })} />
        </div>
        <div className="mb-4">
          <span className="mb-1.5 block text-xs font-medium text-muted">{t("settings.ecoIdle")}</span>
          <input
            type="number" min={3} max={600} className={`${inputCls} w-40`}
            value={form.ecoIdleSecs}
            onChange={(e) => setForm({ ...form, ecoIdleSecs: Math.min(600, Math.max(3, Number(e.target.value) || 3)) })}
          />
        </div>
        <div className="mb-4 flex items-center justify-between">
          <span>{t("settings.ecoTrimLow")}</span>
          <Switch label={t("settings.ecoTrimLow")} checked={form.ecoTrimOnlyWhenLowRam} onChange={(v) => setForm({ ...form, ecoTrimOnlyWhenLowRam: v })} />
        </div>
        {form.ecoTrimOnlyWhenLowRam && (
          <div className="mb-4">
            <span className="mb-1.5 block text-xs font-medium text-muted">{t("settings.ecoLowPct")}</span>
            <input
              type="number" min={5} max={90} className={`${inputCls} w-40`}
              value={form.ecoLowRamPercent}
              onChange={(e) => setForm({ ...form, ecoLowRamPercent: Math.min(90, Math.max(5, Number(e.target.value) || 5)) })}
            />
          </div>
        )}
        <div className="flex items-center justify-between">
          <span>{t("settings.ecoMinimize")}</span>
          <Switch label={t("settings.ecoMinimize")} checked={form.ecoMinimize} onChange={(v) => setForm({ ...form, ecoMinimize: v })} />
        </div>
      </section>
      <div className="flex items-center gap-2">
        <Button variant="primary" disabled={save.isPending} onClick={() => save.mutate(form)}>{t("settings.save")}</Button>
        <Button onClick={() => openLogs.mutate(undefined)}>{t("settings.openLogs")}</Button>
      </div>
    </>
  );
}

function Row({ label, children }: { label: string; children: React.ReactNode }) {
  return (
    <div className="flex items-center justify-between border-b border-line py-3 last:border-0">
      <span className="text-muted">{label}</span>
      <span className="select-text">{children}</span>
    </div>
  );
}

function Flag({ ok, yes, no }: { ok: boolean; yes: string; no: string }) {
  return ok ? (
    <span className="inline-flex items-center gap-1.5 text-success"><CheckCircle2 size={15} />{yes}</span>
  ) : (
    <span className="inline-flex items-center gap-1.5 text-danger"><XCircle size={15} />{no}</span>
  );
}

export function SettingsPage() {
  const t = useT();
  const [appVersion, setAppVersion] = useState("");
  useEffect(() => { getVersion().then(setAppVersion).catch(() => {}); }, []);
  const { data, isLoading, error } = useSandbox();
  const { data: bundled } = useBundledSandboxie();
  return (
    <div className="h-full overflow-y-auto p-8">
      <h1 className="mb-6 text-2xl font-bold">{t("settings.title")}</h1>
      <div className="max-w-xl space-y-5">
        <SettingsForm />
        <section className="rounded-xl border border-line bg-surface p-5">
          <h2 className="mb-2 font-semibold">{t("sandboxie.title")}</h2>
          {isLoading && <p className="text-muted">{t("sandboxie.checking")}</p>}
          {error && <p className="text-danger">{String(error)}</p>}
          {data && (
            <>
              <Row label={t("sandboxie.isInstalled")}><Flag ok={data.installed} yes={t("sandboxie.yes")} no={t("sandboxie.no")} /></Row>
              <Row label={t("sandboxie.installDir")}><span className="font-mono text-xs">{data.installDir ?? "—"}</span></Row>
              <Row label={t("sandboxie.version")}>{data.version ?? "—"}</Row>
              <Row label={t("sandboxie.service")}><Flag ok={data.serviceRunning} yes={t("sandboxie.on")} no={t("sandboxie.off")} /></Row>
              <Row label={t("sandboxie.driver")}><Flag ok={data.driverRunning} yes={t("sandboxie.on")} no={t("sandboxie.off")} /></Row>
              {!data.installed && bundled && <InstallSandboxieButton version={bundled} />}
              {!data.installed && !bundled && (
                <p className="mt-3 text-xs text-warn">
                  {t("sandboxie.manualInstall")}
                </p>
              )}
            </>
          )}
        </section>
        <section className="rounded-xl border border-line bg-surface p-5">
          <h2 className="mb-2 font-semibold">{t("settings.about")}</h2>
          <Row label={t("settings.version")}>{appVersion || "—"}</Row>
        </section>
      </div>
    </div>
  );
}
