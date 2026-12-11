import { useMemo, useState } from "react";
import { useQuery } from "@tanstack/react-query";
import { LayoutGrid, Columns3, Layers, Tag, Save, RotateCcw, Crosshair } from "lucide-react";
import { ipc } from "../../lib/ipc";
import { useAction, useInstances } from "../../lib/hooks";
import { toast } from "../../lib/toast";
import { Button, IconButton } from "../../components/Button";
import type { ArrangeMode } from "../../lib/types";
import { useT } from "../../i18n";

export function WindowsPage() {
  const t = useT();
  const { data: windows = [] } = useQuery({
    queryKey: ["windows"],
    queryFn: ipc.listWindows,
    refetchInterval: 2000,
  });
  const { data: instances = [] } = useInstances();
  const [selected, setSelected] = useState<Set<number>>(new Set());

  const arrange = useAction(ipc.arrangeWindows, (n) => t("windows.arranged", { n }));
  const tag = useAction(ipc.tagWindowTitles, (n) => t("windows.tagged", { n }));
  const save = useAction(ipc.saveLayout, (n) => t("windows.saved", { n }));
  const restore = useAction(ipc.restoreLayout, (n) => t("windows.restored", { n }));
  const focus = useAction(ipc.focusInstance);

  const groups = useMemo(() => {
    const m = new Map<number, typeof windows>();
    for (const w of windows) m.set(w.instanceId, [...(m.get(w.instanceId) ?? []), w]);
    return [...m.entries()].map(([id, list]) => ({
      id, list, name: instances.find((i) => i.id === id)?.displayName ?? t("app.instanceFallback", { id }),
    }));
  }, [windows, instances]);

  const toggle = (id: number) =>
    setSelected((s) => {
      const n = new Set(s);
      if (n.has(id)) n.delete(id); else n.add(id);
      return n;
    });

  const run = (mode: ArrangeMode) => {
    const ids = [...selected].filter((id) => groups.some((g) => g.id === id));
    arrange.mutate({ mode, instanceIds: ids.length > 0 ? ids : null });
  };
  const busy = arrange.isPending || tag.isPending || save.isPending || restore.isPending;

  return (
    <div className="h-full overflow-y-auto p-8">
      <h1 className="mb-2 text-2xl font-bold">{t("windows.title")}</h1>
      <p className="mb-5 text-muted">
        {t("windows.subtitleBase")} {selected.size > 0 ? t("windows.selected", { n: selected.size }) : t("windows.noneSelected")}
      </p>
      <div className="mb-6 flex flex-wrap items-center gap-2">
        <Button icon={<LayoutGrid size={15} />} disabled={busy} onClick={() => run("grid")}>{t("windows.grid")}</Button>
        <Button icon={<Columns3 size={15} />} disabled={busy} onClick={() => run("columns")}>{t("windows.columns")}</Button>
        <Button icon={<Layers size={15} />} disabled={busy} onClick={() => run("cascade")}>{t("windows.cascade")}</Button>
        <div className="mx-1 h-6 w-px bg-line" />
        <Button icon={<Tag size={15} />} disabled={busy} onClick={() => tag.mutate(undefined)}>{t("windows.tag")}</Button>
        <Button icon={<Save size={15} />} disabled={busy} onClick={() => save.mutate(undefined)}>{t("windows.saveLayout")}</Button>
        <Button icon={<RotateCcw size={15} />} disabled={busy} onClick={() => restore.mutate(undefined)}>{t("windows.restoreLayout")}</Button>
      </div>
      {groups.length === 0 ? (
        <div className="rounded-xl border border-dashed border-line py-14 text-center text-muted">{t("windows.empty")}</div>
      ) : (
        <div className="space-y-4">
          {groups.map((g) => (
            <section key={g.id} className="rounded-xl border border-line bg-surface">
              <label className="flex cursor-pointer items-center gap-2 border-b border-line px-4 py-2.5 font-semibold">
                <input type="checkbox" checked={selected.has(g.id)} onChange={() => toggle(g.id)} />
                <span className="flex-1 truncate">{g.name}</span>
                <span className="text-xs font-normal text-muted">{t("windows.count", { n: g.list.length })}</span>
              </label>
              {g.list.map((w) => (
                <div key={w.hwnd} className="flex items-center gap-3 border-b border-line px-4 py-2 text-sm last:border-0">
                  <span className="min-w-0 flex-1 truncate" title={w.title}>{w.title || t("windows.untitled")}</span>
                  {w.minimized && <span className="rounded-full bg-surface-2 px-2 py-0.5 text-[11px] text-muted">{t("windows.minimized")}</span>}
                  <span className="font-mono text-xs text-muted">{w.width}×{w.height}</span>
                  <span className="font-mono text-xs text-muted">PID {w.pid}</span>
                  <IconButton title={t("common.focus")} variant="subtle" onClick={() => focus.mutate(g.id, { onSuccess: () => toast.info(t("windows.focused")) })}>
                    <Crosshair size={14} />
                  </IconButton>
                </div>
              ))}
            </section>
          ))}
        </div>
      )}
    </div>
  );
}
