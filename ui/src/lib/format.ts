export function fmtBytes(b: number): string {
  const mb = b / (1024 * 1024);
  if (mb >= 1024) return `${(mb / 1024).toFixed(1)} GB`;
  return `${mb >= 10 ? Math.round(mb) : mb.toFixed(1)} MB`;
}

/** Deterministic hue per device group so same-device instances match. */
export const groupHue = (g: number) => (g * 137.508) % 360;
