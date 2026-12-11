import { useState } from "react";
import { Modal, Field, inputCls } from "../../components/Modal";
import { Button } from "../../components/Button";
import { ipc } from "../../lib/ipc";
import { useAction, useProfiles } from "../../lib/hooks";
import type { BoxPreset } from "../../lib/types";
import { useT, type Key } from "../../i18n";

const PRESETS: { id: BoxPreset; label: Key }[] = [
  { id: "game", label: "instance.presetGame" },
  { id: "game_no_net", label: "instance.presetGameNoNet" },
  { id: "app", label: "instance.presetApp" },
];

export function CreateInstanceDialog({ appId, hasInstances, onClose }: { appId: number; hasInstances: boolean; onClose: () => void }) {
  const t = useT();
  const { data: profiles = [] } = useProfiles();
  const [displayName, setDisplayName] = useState("");
  const [profileId, setProfileId] = useState("");
  const [preset, setPreset] = useState<BoxPreset>("game");
  const create = useAction(ipc.createInstance, t("instance.created"));

  const submit = (e: React.FormEvent) => {
    e.preventDefault();
    create.mutate(
      {
        appId,
        displayName: displayName.trim() || undefined,
        profileId: profileId ? Number(profileId) : undefined,
        preset,
      },
      { onSuccess: onClose },
    );
  };

  return (
    <Modal title={t("instance.createTitle")} onClose={onClose}>
      <form onSubmit={submit}>
        {hasInstances && (
          <p className="mb-4 rounded-md border border-accent/30 bg-accent/10 px-3 py-2 text-xs text-slate-200">
            {t("instance.createHint")}
          </p>
        )}
        <Field label={t("instance.displayNameOpt")}>
          <input className={inputCls} value={displayName} onChange={(e) => setDisplayName(e.target.value)} />
        </Field>
        <Field label={t("instance.profileOpt")}>
          <select className={inputCls} value={profileId} onChange={(e) => setProfileId(e.target.value)}>
            <option value="">{t("common.none")}</option>
            {profiles.map((p) => <option key={p.id} value={p.id}>{p.name}</option>)}
          </select>
        </Field>
        <Field label={t("instance.preset")}>
          <select className={inputCls} value={preset} onChange={(e) => setPreset(e.target.value as BoxPreset)}>
            {PRESETS.map((p) => <option key={p.id} value={p.id}>{t(p.label)}</option>)}
          </select>
        </Field>
        <div className="flex justify-end gap-2 pt-1">
          <Button type="button" onClick={onClose}>{t("common.cancel")}</Button>
          <Button type="submit" variant="primary" disabled={create.isPending}>{t("common.create")}</Button>
        </div>
      </form>
    </Modal>
  );
}
