import { useState } from "react";
import { Trash2, Users } from "lucide-react";
import { ipc } from "../../lib/ipc";
import { useAction, useProfiles } from "../../lib/hooks";
import { Button, IconButton } from "../../components/Button";
import { Field, inputCls } from "../../components/Modal";
import { useT } from "../../i18n";

export const PROFILE_COLORS = ["#7C5CFF", "#22D3EE", "#22C55E", "#F59E0B", "#EF4444", "#EC4899"];

function CreateForm() {
  const t = useT();
  const [name, setName] = useState("");
  const [color, setColor] = useState(PROFILE_COLORS[0]);
  const [notes, setNotes] = useState("");
  const add = useAction(ipc.addProfile, t("profiles.created"));

  const submit = (e: React.FormEvent) => {
    e.preventDefault();
    if (!name.trim()) return;
    add.mutate(
      { name: name.trim(), color, notes: notes.trim() || undefined },
      { onSuccess: () => { setName(""); setNotes(""); } },
    );
  };

  return (
    <form onSubmit={submit} className="rounded-xl border border-line bg-surface p-5">
      <h2 className="mb-4 font-semibold">{t("profiles.createTitle")}</h2>
      <Field label={t("profiles.name")}>
        <input className={inputCls} value={name} onChange={(e) => setName(e.target.value)} placeholder={t("profiles.namePlaceholder")} />
      </Field>
      <Field label={t("profiles.color")}>
        <div className="flex gap-2">
          {PROFILE_COLORS.map((c) => (
            <button
              type="button" key={c} aria-label={c} onClick={() => setColor(c)}
              className={`h-7 w-7 rounded-full transition ${color === c ? "ring-2 ring-white ring-offset-2 ring-offset-surface" : "opacity-70 hover:opacity-100"}`}
              style={{ background: c }}
            />
          ))}
        </div>
      </Field>
      <Field label={t("profiles.notes")}>
        <textarea className={`${inputCls} h-20 resize-none py-2`} value={notes} onChange={(e) => setNotes(e.target.value)} />
      </Field>
      <Button type="submit" variant="primary" disabled={!name.trim() || add.isPending}>{t("profiles.create")}</Button>
    </form>
  );
}

export function ProfilesPage() {
  const t = useT();
  const { data = [] } = useProfiles();
  const remove = useAction(ipc.removeProfile, t("profiles.deleted"));
  return (
    <div className="h-full overflow-y-auto p-8">
      <h1 className="mb-1 text-2xl font-bold">{t("profiles.title")}</h1>
      <p className="mb-6 text-muted">{t("profiles.subtitle")}</p>
      <div className="grid gap-6 lg:grid-cols-[minmax(0,1fr)_340px]">
        <div className="space-y-3">
          {data.length === 0 && (
            <div className="flex flex-col items-center rounded-xl border border-dashed border-line py-14 text-muted">
              <Users size={32} className="mb-3 opacity-60" />
              <p>{t("profiles.empty")}</p>
            </div>
          )}
          {data.map((p) => (
            <div key={p.id} className="flex items-center gap-4 rounded-xl border border-line bg-surface p-4">
              <span className="h-10 w-10 shrink-0 rounded-lg" style={{ background: p.color }} />
              <div className="min-w-0 flex-1">
                <div className="truncate font-semibold">{p.name}</div>
                <div className="truncate text-xs text-muted">{p.notes || t("profiles.noNotes")}</div>
              </div>
              <IconButton title={t("profiles.delete")} variant="danger" onClick={() => remove.mutate(p.id)}><Trash2 size={15} /></IconButton>
            </div>
          ))}
        </div>
        <CreateForm />
      </div>
    </div>
  );
}
