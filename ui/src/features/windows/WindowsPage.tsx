import { useMemo, useState } from "react";
import { useQuery } from "@tanstack/react-query";
import { LayoutGrid, Columns3, Layers, Tag, Save, RotateCcw, Crosshair } from "lucide-react";
import { ipc } from "../../lib/ipc";
import { useAction, useInstances } from "../../lib/hooks";
import { toast } from "../../lib/toast";
import { Button, IconButton } from "../../components/Button";
import type { ArrangeMode } from "../../lib/types";

export function WindowsPage() {
  const { data: windows = [] } = useQuery({
    queryKey: ["windows"],
    queryFn: ipc.listWindows,
    refetchInterval: 2000,
  });
  const { data: instances = [] } = useInstances();
  const [selected, setSelected] = useState<Set<number>>(new Set());

  const arrange = useAction(ipc.arrangeWindows, (n) => `Đã sắp xếp ${n} cửa sổ`);
  const tag = useAction(ipc.tagWindowTitles, (n) => `Đã gắn tên cho ${n} cửa sổ`);
  const save = useAction(ipc.saveLayout, (n) => `Đã lưu bố cục ${n} cửa sổ`);
  const restore = useAction(ipc.restoreLayout, (n) => `Đã khôi phục ${n} cửa sổ`);
  const focus = useAction(ipc.focusInstance);

  const groups = useMemo(() => {
    const m = new Map<number, typeof windows>();
    for (const w of windows) m.set(w.instanceId, [...(m.get(w.instanceId) ?? []), w]);
    return [...m.entries()].map(([id, list]) => ({
      id, list, name: instances.find((i) => i.id === id)?.displayName ?? `Instance #${id}`,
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
      <h1 className="mb-2 text-2xl font-bold">Cửa sổ</h1>
      <p className="mb-5 text-muted">
        Sắp xếp cửa sổ game. {selected.size > 0 ? `Đã chọn ${selected.size} instance.` : "Không chọn gì = áp dụng cho tất cả."}
      </p>
      <div className="mb-6 flex flex-wrap items-center gap-2">
        <Button icon={<LayoutGrid size={15} />} disabled={busy} onClick={() => run("grid")}>Lưới</Button>
        <Button icon={<Columns3 size={15} />} disabled={busy} onClick={() => run("columns")}>Cột</Button>
        <Button icon={<Layers size={15} />} disabled={busy} onClick={() => run("cascade")}>Xếp tầng</Button>
        <div className="mx-1 h-6 w-px bg-line" />
        <Button icon={<Tag size={15} />} disabled={busy} onClick={() => tag.mutate(undefined)}>Gắn tên cửa sổ</Button>
        <Button icon={<Save size={15} />} disabled={busy} onClick={() => save.mutate(undefined)}>Lưu bố cục</Button>
        <Button icon={<RotateCcw size={15} />} disabled={busy} onClick={() => restore.mutate(undefined)}>Khôi phục bố cục</Button>
      </div>
      {groups.length === 0 ? (
        <div className="rounded-xl border border-dashed border-line py-14 text-center text-muted">Chưa có cửa sổ nào đang mở.</div>
      ) : (
        <div className="space-y-4">
          {groups.map((g) => (
            <section key={g.id} className="rounded-xl border border-line bg-surface">
              <label className="flex cursor-pointer items-center gap-2 border-b border-line px-4 py-2.5 font-semibold">
                <input type="checkbox" checked={selected.has(g.id)} onChange={() => toggle(g.id)} />
                <span className="flex-1 truncate">{g.name}</span>
                <span className="text-xs font-normal text-muted">{g.list.length} cửa sổ</span>
              </label>
              {g.list.map((w) => (
                <div key={w.hwnd} className="flex items-center gap-3 border-b border-line px-4 py-2 text-sm last:border-0">
                  <span className="min-w-0 flex-1 truncate" title={w.title}>{w.title || "(không tiêu đề)"}</span>
                  {w.minimized && <span className="rounded-full bg-surface-2 px-2 py-0.5 text-[11px] text-muted">Thu nhỏ</span>}
                  <span className="font-mono text-xs text-muted">{w.width}×{w.height}</span>
                  <span className="font-mono text-xs text-muted">PID {w.pid}</span>
                  <IconButton title="Focus" variant="subtle" onClick={() => focus.mutate(g.id, { onSuccess: () => toast.info("Đã focus cửa sổ") })}>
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
