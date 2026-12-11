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
import { useT } from "../../i18n";

export interface GamePrefill { name: string; exePath: string; args?: string | null; workDir?: string | null }

export function AddGameDialog({ onClose, app, prefill, onFind }: { onClose: () => void; app?: App; prefill?: GamePrefill; onFind?: () => void }) {
  const t = useT();
  const [name, setName] = useState(app?.name ?? prefill?.name ?? "");
  const [exePath, setExePath] = useState(app?.exePath ?? prefill?.exePath ?? "");
  const [args, setArgs] = useState(app?.args ?? prefill?.args ?? "");
  const workDir = app?.workDir ?? prefill?.workDir ?? undefined;
  const [category, setCategory] = useState(app?.category ?? "game");
  const selectApp = useNav((s) => s.selectApp);
  const add = useAction(ipc.addApp, t("game.added"));
  const update = useAction(ipc.updateApp, t("game.saved"));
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
    const input = { name: name.trim(), exePath: exePath.trim(), args: args.trim() || undefined, workDir, category };
    if (app) update.mutate({ id: app.id, input }, { onSuccess: onClose });
    else add.mutate(input, { onSuccess: (a) => { selectApp(a.id); onClose(); } });
  };

  return (
    <Modal title={app ? t("game.editTitle") : t("game.addTitle")} onClose={onClose}>
      <form onSubmit={submit}>
        {!app && onFind && (
          <div className="mb-4 flex items-center justify-between rounded-md border border-line bg-bg px-3 py-2">
            <span className="text-xs text-muted">{t("find.or")}</span>
            <Button type="button" size="sm" onClick={onFind}>{t("find.button")}</Button>
          </div>
        )}
        <Field label={t("game.exe")}>
          <div className="flex gap-2">
            <input className={inputCls} value={exePath} onChange={(e) => setExePath(e.target.value)} placeholder="C:\Games\game.exe" />
            <Button type="button" onClick={pick}>{t("common.browse")}</Button>
          </div>
        </Field>
        <Field label={t("game.name")}>
          <input className={inputCls} value={name} onChange={(e) => setName(e.target.value)} />
        </Field>
        <Field label={t("game.args")}>
          <input className={inputCls} value={args} onChange={(e) => setArgs(e.target.value)} />
        </Field>
        <Field label={t("game.type")}>
          <select className={inputCls} value={category} onChange={(e) => setCategory(e.target.value)}>
            <option value="game">{t("common.game")}</option>
            <option value="app">{t("common.app")}</option>
          </select>
        </Field>
        <div className="flex justify-end gap-2 pt-1">
          <Button type="button" onClick={onClose}>{t("common.cancel")}</Button>
          <Button type="submit" variant="primary" disabled={!name.trim() || !exePath.trim() || pending}>{app ? t("common.save") : t("common.add")}</Button>
        </div>
      </form>
    </Modal>
  );
}
