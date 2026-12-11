export function hash(s: string): number {
  let h = 2166136261;
  for (let i = 0; i < s.length; i++) {
    h ^= s.charCodeAt(i);
    h = Math.imul(h, 16777619);
  }
  return h >>> 0;
}

export function coverGradient(name: string): string {
  const h = hash(name);
  const a = h % 360;
  const b = (a + 40 + ((h >> 8) % 80)) % 360;
  const angle = 120 + ((h >> 16) % 80);
  return `linear-gradient(${angle}deg, hsl(${a} 70% 42%), hsl(${b} 75% 28%))`;
}

export function initials(name: string): string {
  const parts = name.trim().split(/\s+/).filter(Boolean);
  if (parts.length === 0) return "?";
  if (parts.length === 1) return parts[0].slice(0, 2).toUpperCase();
  return (parts[0][0] + parts[1][0]).toUpperCase();
}

export function fileStem(path: string): string {
  const base = path.split(/[\\/]/).pop() ?? path;
  return base.replace(/\.[^.]+$/, "");
}
