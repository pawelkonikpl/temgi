// The four-square Temgi mark.
const SQUARES: [number, number, number][] = [[2.5, 2.5, 1], [11.5, 2.5, 0.65], [2.5, 11.5, 0.65], [11.5, 11.5, 1]];

export function BrandMark() {
  return (
    <svg width="18" height="18" viewBox="0 0 20 20" fill="none" aria-hidden="true">
      {SQUARES.map(([x, y, o]) => (
        <rect key={`${x}-${y}`} x={x} y={y} width="6" height="6" rx="1.5" fill="currentColor" fillOpacity={o} />
      ))}
    </svg>
  );
}
