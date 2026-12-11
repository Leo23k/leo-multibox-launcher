import { Library, Users, Activity, AppWindow, Settings, type LucideIcon } from "lucide-react";
import { useNav, type Page } from "../lib/nav";
import { useT, type Key } from "../i18n";

interface Item { id: Page | null; label: Key; icon: LucideIcon }
const top: Item[] = [
  { id: "library", label: "nav.library", icon: Library },
  { id: "profiles", label: "nav.profiles", icon: Users },
  { id: "monitor", label: "nav.monitor", icon: Activity },
  { id: "windows", label: "nav.windows", icon: AppWindow },
];

function NavBtn({ item }: { item: Item }) {
  const t = useT();
  const { page, setPage } = useNav();
  const label = t(item.label);
  const Icon = item.icon;
  const disabled = item.id === null;
  const active = item.id === page;
  return (
    <button
      disabled={disabled}
      title={disabled ? t("nav.comingSoon", { label }) : label}
      aria-label={label}
      onClick={() => item.id && setPage(item.id)}
      className={`relative flex h-12 w-full flex-col items-center justify-center gap-0.5 transition ${
        active ? "bg-accent/10 text-white" : "text-muted hover:text-white hover:bg-white/5"
      } ${disabled ? "!cursor-not-allowed opacity-35 hover:!bg-transparent hover:!text-muted" : ""}`}
    >
      {active && <span className="absolute left-0 top-2 bottom-2 w-[3px] rounded-r bg-accent" />}
      <Icon size={20} />
      <span className="text-[9px] leading-none">{label}</span>
    </button>
  );
}

export function Sidebar() {
  return (
    <nav className="flex w-[68px] shrink-0 flex-col justify-between border-r border-line bg-surface py-2">
      <div>{top.map((i) => <NavBtn key={i.label} item={i} />)}</div>
      <NavBtn item={{ id: "settings", label: "nav.settings", icon: Settings }} />
    </nav>
  );
}
