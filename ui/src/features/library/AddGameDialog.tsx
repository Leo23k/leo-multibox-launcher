import { useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { Modal, Field, inputCls } from "../../components/Modal";
import { Button } from "../../components/Button";
import { ipc, errMsg } from "../../lib/ipc";
import { useAction } from "../../lib/hooks";
import { toast } from "../../lib/toast";
import { fileStem } from "../../lib/cover";
import { useNav } from "../../lib/nav";
import type { App } from "../../lib/types";

export function AddGameDialog({ onClose, app }: { onClose: () => void; app?: App }) {
  const [name, setName] = useState(app?.name ?? "");
  const [exePath, setExePath] = useState(app?.exePath ?? "");
  const [args, setArgs] = useState(app?.args ?? "");
  const [category, setCategory] = useState(app?.category ?? "game");
  const selectApp = useNav((s) => s.selectApp);
  const add = useAction(ipc.addApp, "Đã thêm game");
  const update = useAction(ipc.updateApp, "Đã lưu game");
  const pending = add.isPending || update.isPending;

  const pick = async () => {
    try {
      const p = await open({ multiple: false, filters: [{ name: "Executable", extensions: ["exe"] }] });
      if (typeof p === "string") {
        setExePath(p);
        if (!name.trim()) setName(fileStem(p));
      }
    } catch (e) {
      toast.error(errMsg(e));
    }
  };

  const submit = (e: React.FormEvent) => {
    e.preventDefault();
    const input = { name: name.trim(), exePath: exePath.trim(), args: args.trim() || undefined, category };
    if (app) update.mutate({ id: app.id, input }, { onSuccess: onClose });
    else add.mutate(input, { onSuccess: (a) => { selectApp(a.id); onClose(); } });
  };

  return (
    <Modal title={app ? "Sửa game" : "Thêm game"} onClose={onClose}>
      <form onSubmit={submit}>
        <Field label="Tệp thực thi (.exe)">
          <div className="flex gap-2">
            <input className={inputCls} value={exePath} onChange={(e) => setExePath(e.target.value)} placeholder="C:\Games\game.exe" />
            <Button type="button" onClick={pick}>Chọn…</Button>
          </div>
        </Field>
        <Field label="Tên">
          <input className={inputCls} value={name} onChange={(e) => setName(e.target.value)} />
        </Field>
        <Field label="Tham số dòng lệnh (tùy chọn)">
          <input className={inputCls} value={args} onChange={(e) => setArgs(e.target.value)} />
        </Field>
        <Field label="Loại">
          <select className={inputCls} value={category} onChange={(e) => setCategory(e.target.value)}>
            <option value="game">Game</option>
            <option value="app">Ứng dụng</option>
          </select>
        </Field>
        <div className="flex justify-end gap-2 pt-1">
          <Button type="button" onClick={onClose}>Hủy</Button>
          <Button type="submit" variant="primary" disabled={!name.trim() || !exePath.trim() || pending}>{app ? "Lưu" : "Thêm"}</Button>
        </div>
      </form>
    </Modal>
  );
}
