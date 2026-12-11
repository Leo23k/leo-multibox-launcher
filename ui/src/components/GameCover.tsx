import { coverGradient, initials } from "../lib/cover";

export function GameCover({ name, size = 36, className = "", icon }: { name: string; size?: number; className?: string; icon?: string | null }) {
  return (
    <div
      className={`flex shrink-0 items-center justify-center overflow-hidden rounded-md font-bold text-white/90 ${className}`}
      style={{ width: size, height: size, background: coverGradient(name), fontSize: size * 0.38 }}
    >
      {icon ? <img src={icon} alt="" className="h-full w-full object-contain" draggable={false} /> : initials(name)}
    </div>
  );
}
