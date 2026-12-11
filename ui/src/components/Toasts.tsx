import { CheckCircle2, AlertCircle, Info, X } from "lucide-react";
import { useToasts } from "../lib/toast";
import { useT } from "../i18n";

const kinds = {
  success: { icon: CheckCircle2, cls: "border-success/40 text-success" },
  error: { icon: AlertCircle, cls: "border-danger/40 text-danger" },
  info: { icon: Info, cls: "border-accent-2/40 text-accent-2" },
};

export function Toasts() {
  const { items, dismiss } = useToasts();
  const tt = useT();
  return (
    <div className="pointer-events-none fixed bottom-4 right-4 z-50 flex w-80 flex-col gap-2">
      {items.map((t) => {
        const k = kinds[t.kind];
        const Icon = k.icon;
        return (
          <div key={t.id} className={`pointer-events-auto flex items-start gap-2 rounded-lg border bg-surface-2 px-3 py-2.5 shadow-xl ${k.cls}`}>
            <Icon size={16} className="mt-0.5 shrink-0" />
            <p className="flex-1 select-text break-words text-xs text-slate-200">{t.text}</p>
            <button onClick={() => dismiss(t.id)} aria-label={tt("common.close")} className="text-muted hover:text-white"><X size={14} /></button>
          </div>
        );
      })}
    </div>
  );
}
