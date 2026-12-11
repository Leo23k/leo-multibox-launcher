import { useState } from "react";
import { Search, Plus, ScanSearch } from "lucide-react";
import type { App } from "../../lib/types";
import { GameCover } from "../../components/GameCover";
import { Button } from "../../components/Button";
import { inputCls } from "../../components/Modal";
import { useT } from "../../i18n";

export function GameList({
  apps, selectedId, runningByApp, onSelect, onAdd, onFind,
}: {
  apps: App[];
  selectedId: number | null;
  runningByApp: Map<number, number>;
  onSelect: (id: number) => void;
  onAdd: () => void;
  onFind: () => void;
}) {
  const t = useT();
  const [q, setQ] = useState("");
  const filtered = apps.filter((a) => a.name.toLowerCase().includes(q.trim().toLowerCase()));
  return (
    <aside className="flex w-72 shrink-0 flex-col border-r border-line bg-surface/60">
      <div className="p-3">
        <div className="relative">
          <Search size={14} className="absolute left-3 top-1/2 -translate-y-1/2 text-muted" />
          <input className={`${inputCls} pl-8`} placeholder={t("library.search")} value={q} onChange={(e) => setQ(e.target.value)} />
        </div>
      </div>
      <div className="min-h-0 flex-1 overflow-y-auto px-2">
        {filtered.length === 0 && (
          <p className="px-3 py-6 text-center text-xs text-muted">{apps.length === 0 ? t("library.noGames") : t("library.notFound")}</p>
        )}
        {filtered.map((a) => {
          const running = runningByApp.get(a.id) ?? 0;
          const active = a.id === selectedId;
          return (
            <button
              key={a.id}
              onClick={() => onSelect(a.id)}
              className={`mb-0.5 flex w-full items-center gap-3 rounded-md px-2 py-2 text-left transition ${active ? "bg-surface-2" : "hover:bg-white/5"}`}
            >
              <GameCover name={a.name} size={32} icon={a.iconPath} />
              <span className={`min-w-0 flex-1 truncate text-sm ${active ? "font-semibold text-white" : "text-slate-300"}`}>{a.name}</span>
              {running > 0 && (
                <span className="flex items-center gap-1 text-xs text-success">
                  <span className="h-2 w-2 rounded-full bg-success" />{running}
                </span>
              )}
            </button>
          );
        })}
      </div>
      <div className="border-t border-line p-3">
        <Button className="w-full" icon={<Plus size={15} />} onClick={onAdd}>{t("library.addGame")}</Button>
        <Button className="mt-2 w-full" icon={<ScanSearch size={15} />} onClick={onFind}>{t("find.button")}</Button>
      </div>
    </aside>
  );
}
