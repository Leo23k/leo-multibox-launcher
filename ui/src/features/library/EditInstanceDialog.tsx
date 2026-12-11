import { useState } from "react";
import { Modal, Field, inputCls } from "../../components/Modal";
import { Button } from "../../components/Button";
import { ipc } from "../../lib/ipc";
import { useAction, useProfiles } from "../../lib/hooks";
import type { Instance } from "../../lib/types";

export function EditInstanceDialog({ instance, onClose }: { instance: Instance; onClose: () => void }) {
  const { data: profiles = [] } = useProfiles();
  const [displayName, setDisplayName] = useState(instance.displayName);
  const [profileId, setProfileId] = useState(instance.profileId?.toString() ?? "");
  const [autoRestart, setAutoRestart] = useState(instance.autoRestart);
  const update = useAction(ipc.updateInstance, "Đã lưu instance");

  const submit = (e: React.FormEvent) => {
    e.preventDefault();
    update.mutate(
      { id: instance.id, input: { displayName: displayName.trim(), profileId: profileId ? Number(profileId) : null, autoRestart } },
      { onSuccess: onClose },
    );
  };

  return (
    <Modal title="Sửa instance" onClose={onClose}>
      <form onSubmit={submit}>
        <Field label="Tên hiển thị">
          <input className={inputCls} value={displayName} onChange={(e) => setDisplayName(e.target.value)} />
        </Field>
        <Field label="Hồ sơ">
          <select className={inputCls} value={profileId} onChange={(e) => setProfileId(e.target.value)}>
            <option value="">— Không —</option>
            {profiles.map((p) => <option key={p.id} value={p.id}>{p.name}</option>)}
          </select>
        </Field>
        <label className="mb-4 flex cursor-pointer items-center gap-2 text-sm">
          <input type="checkbox" checked={autoRestart} onChange={(e) => setAutoRestart(e.target.checked)} />
          Tự động chạy lại khi thoát
        </label>
        <div className="flex justify-end gap-2 pt-1">
          <Button type="button" onClick={onClose}>Hủy</Button>
          <Button type="submit" variant="primary" disabled={!displayName.trim() || update.isPending}>Lưu</Button>
        </div>
      </form>
    </Modal>
  );
}
