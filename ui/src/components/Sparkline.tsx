export function Sparkline({
  data, width = 80, height = 20, max, color = "var(--color-accent-2)",
}: { data: number[]; width?: number; height?: number; max?: number; color?: string }) {
  if (data.length < 2) return <svg width={width} height={height} aria-hidden />;
  const hi = max ?? Math.max(...data, 1);
  const step = width / (data.length - 1);
  const pts = data.map((v, i) => `${(i * step).toFixed(1)},${(height - 1 - Math.min(v / hi, 1) * (height - 2)).toFixed(1)}`);
  return (
    <svg width={width} height={height} aria-hidden className="shrink-0">
      <polyline points={pts.join(" ")} fill="none" stroke={color} strokeWidth={1.3} strokeLinejoin="round" />
    </svg>
  );
}
