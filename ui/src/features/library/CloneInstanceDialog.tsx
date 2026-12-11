import { useState } from "react";
import { Modal, Field, inputCls } from "../../components/Modal";
import { Button } from "../../components/Button";
import { ipc } from "../../lib/ipc";
import { useAction } from "../../lib/hooks";
import type { Instance } from "../../lib/types";
import { useT } from "../../i18n";

export function CloneInstanceDialog({ instance, onClose }: { instance: Instance; onClose: () => void }) {
  const t = useT();
  const [name, setName] = useState(t("instance.cloneDefaultName", { name: instance.displayName }));
  const clone = useAction(ipc.cloneInstance, t("instance.cloned"));

  const submit = (e: React.FormEvent) => {
    e.preventDefault();
    if (clone.isPending) return;
    clone.mutate({ id: instance.id, displayName: name.trim() || null }, { onSuccess: onClose });
  };

  return (
    <Modal title={t("instance.cloneTitle")} onClose={() => !clone.isPending && onClose()}>
      <form onSubmit={submit}>
        <p className="mb-4 text-xs text-muted">
          {t("instance.cloneHint")}
        </p>
        <Field label={t("instance.displayName")}>
          <input className={inputCls} autoFocus value={name} disabled={clone.isPending} onChange={(e) => setName(e.target.value)} />
        </Field>
        {clone.isPending && <p className="mb-4 text-xs text-warn">{t("instance.cloneCopying")}</p>}
        <div className="flex justify-end gap-2 pt-1">
          <Button type="button" disabled={clone.isPending} onClick={onClose}>{t("common.cancel")}</Button>
          <Button type="submit" variant="primary" disabled={!name.trim() || clone.isPending}>
            {clone.isPending ? t("instance.cloning") : t("instance.clone")}
          </Button>
        </div>
      </form>
    </Modal>
  );
}
