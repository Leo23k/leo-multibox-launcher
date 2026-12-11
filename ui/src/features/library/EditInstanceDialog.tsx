import { useState } from "react";
import { Modal, Field, inputCls } from "../../components/Modal";
import { Button } from "../../components/Button";
import { ipc } from "../../lib/ipc";
import { useAction, useProfiles } from "../../lib/hooks";
import type { Instance } from "../../lib/types";
import { useT } from "../../i18n";

export function EditInstanceDialog({ instance, onClose }: { instance: Instance; onClose: () => void }) {
  const t = useT();
  const { data: profiles = [] } = useProfiles();
  const [displayName, setDisplayName] = useState(instance.displayName);
  const [profileId, setProfileId] = useState(instance.profileId?.toString() ?? "");
  const [autoRestart, setAutoRestart] = useState(instance.autoRestart);
  const [ecoEnabled, setEcoEnabled] = useState(instance.ecoEnabled);
  const update = useAction(async (v: Parameters<typeof ipc.updateInstance>[0]) => {
    const r = await ipc.updateInstance(v);
    if (ecoEnabled !== instance.ecoEnabled) await ipc.setInstanceEco({ id: instance.id, enabled: ecoEnabled });
    return r;
  }, t("instance.saved"));

  const submit = (e: React.FormEvent) => {
    e.preventDefault();
    update.mutate(
      { id: instance.id, input: { displayName: displayName.trim(), profileId: profileId ? Number(profileId) : null, autoRestart } },
      { onSuccess: onClose },
    );
  };

  return (
    <Modal title={t("instance.editTitle")} onClose={onClose}>
      <form onSubmit={submit}>
        <Field label={t("instance.displayName")}>
          <input className={inputCls} value={displayName} onChange={(e) => setDisplayName(e.target.value)} />
        </Field>
        <Field label={t("instance.profile")}>
          <select className={inputCls} value={profileId} onChange={(e) => setProfileId(e.target.value)}>
            <option value="">{t("common.none")}</option>
            {profiles.map((p) => <option key={p.id} value={p.id}>{p.name}</option>)}
          </select>
        </Field>
        <label className="mb-4 flex cursor-pointer items-center gap-2 text-sm">
          <input type="checkbox" checked={autoRestart} onChange={(e) => setAutoRestart(e.target.checked)} />
          {t("instance.autoRestartLong")}
        </label>
        <label className="mb-4 flex cursor-pointer items-center gap-2 text-sm">
          <input type="checkbox" checked={ecoEnabled} onChange={(e) => setEcoEnabled(e.target.checked)} />
          {t("instance.ecoAllow")}
        </label>
        <div className="flex justify-end gap-2 pt-1">
          <Button type="button" onClick={onClose}>{t("common.cancel")}</Button>
          <Button type="submit" variant="primary" disabled={!displayName.trim() || update.isPending}>{t("common.save")}</Button>
        </div>
      </form>
    </Modal>
  );
}
