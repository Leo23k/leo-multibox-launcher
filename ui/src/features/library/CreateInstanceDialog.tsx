import { useState } from "react";
import { Modal, Field, inputCls } from "../../components/Modal";
import { Button } from "../../components/Button";
import { ipc } from "../../lib/ipc";
import { useAction, useProfiles } from "../../lib/hooks";
import type { BoxPreset } from "../../lib/types";

const PRESETS: { id: BoxPreset; label: string }[] = [
  { id: "game", label: "Game" },
  { id: "game_no_net", label: "Game (chặn Internet)" },
  { id: "app", label: "Ứng dụng" },
];

export function CreateInstanceDialog({ appId, onClose }: { appId: number; onClose: () => void }) {
  const { data: profiles = [] } = useProfiles();
  const [displayName, setDisplayName] = useState("");
  const [profileId, setProfileId] = useState("");
  const [preset, setPreset] = useState<BoxPreset>("game");
  const create = useAction(ipc.createInstance, "Đã tạo instance");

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
    <Modal title="Tạo instance" onClose={onClose}>
      <form onSubmit={submit}>
        <Field label="Tên hiển thị (tùy chọn)">
          <input className={inputCls} value={displayName} onChange={(e) => setDisplayName(e.target.value)} />
        </Field>
        <Field label="Hồ sơ (tùy chọn)">
          <select className={inputCls} value={profileId} onChange={(e) => setProfileId(e.target.value)}>
            <option value="">— Không —</option>
            {profiles.map((p) => <option key={p.id} value={p.id}>{p.name}</option>)}
          </select>
        </Field>
        <Field label="Preset sandbox">
          <select className={inputCls} value={preset} onChange={(e) => setPreset(e.target.value as BoxPreset)}>
            {PRESETS.map((p) => <option key={p.id} value={p.id}>{p.label}</option>)}
          </select>
        </Field>
        <div className="flex justify-end gap-2 pt-1">
          <Button type="button" onClick={onClose}>Hủy</Button>
          <Button type="submit" variant="primary" disabled={create.isPending}>Tạo</Button>
        </div>
      </form>
    </Modal>
  );
}
