import type { ButtonHTMLAttributes, ReactNode } from "react";

type Variant = "primary" | "ghost" | "danger" | "success" | "subtle";
const styles: Record<Variant, string> = {
  primary: "bg-accent text-white hover:brightness-110",
  success: "bg-success/90 text-black hover:bg-success",
  subtle: "bg-surface-2 text-slate-200 hover:bg-[#252c40] border border-line",
  ghost: "bg-transparent text-muted hover:text-white hover:bg-white/5",
  danger: "bg-danger/15 text-danger hover:bg-danger/25 border border-danger/30",
};

interface Props extends ButtonHTMLAttributes<HTMLButtonElement> {
  variant?: Variant;
  icon?: ReactNode;
  size?: "sm" | "md";
}

export function Button({ variant = "subtle", icon, size = "md", className = "", children, ...rest }: Props) {
  const pad = size === "sm" ? "h-8 px-3 text-xs" : "h-9 px-4 text-sm";
  return (
    <button
      {...rest}
      className={`inline-flex items-center justify-center gap-2 rounded-md font-medium transition disabled:opacity-40 ${pad} ${styles[variant]} ${className}`}
    >
      {icon}
      {children}
    </button>
  );
}

export function IconButton({
  variant = "ghost", className = "", children, title, ...rest
}: Omit<Props, "icon" | "size"> & { title: string }) {
  return (
    <button
      {...rest}
      title={title}
      aria-label={title}
      className={`inline-flex h-8 w-8 items-center justify-center rounded-md transition disabled:opacity-40 ${styles[variant]} ${className}`}
    >
      {children}
    </button>
  );
}
