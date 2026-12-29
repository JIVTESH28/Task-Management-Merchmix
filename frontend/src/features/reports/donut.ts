import type { Bar } from "./reportData";

const MAX_NAMED = 6;
const SHADES = ["#111111", "#9a9a9a", "#4a4a4a", "#bdbdbd", "#707070", "#d4d4d4"];
const OTHER_SHADE = "#e8e8e8";
export const LABEL_HEIGHT = 34;

/** `start` and `share` are the exact place and size in percent of the ring. `percent` is rounded for reading. */
export interface Slice extends Bar { start: number; share: number; percent: number; shade: string }
export interface Spot { side: -1 | 1; y: number }

/** Turns counts into slices: empty ones are dropped, and the smallest beyond six are joined as "Other". */
export function toSlices(bars: Bar[]): Slice[] {
  const total = bars.reduce((sum, { value }) => sum + value, 0);
  const filled = bars.map((bar, index) => ({ ...bar, shade: SHADES[index % SHADES.length] })).filter(({ value }) => value > 0);
  const named = new Set([...filled].sort((a, b) => b.value - a.value).slice(0, MAX_NAMED));
  const rest = filled.filter((bar) => !named.has(bar)).reduce((sum, { value }) => sum + value, 0);
  const slices = filled.filter((bar) => named.has(bar));
  if (rest > 0) slices.push({ label: "Other", value: rest, shade: OTHER_SHADE });
  let before = 0;
  return slices.map((slice) => {
    const share = (slice.value / total) * 100;
    const start = before;
    before += share;
    return { ...slice, start, share, percent: Math.round(share) };
  });
}

/** Moves the labels of one side apart so that they do not overlap, keeping the group centred where it was. */
function spread(column: Spot[]) {
  const middle = (spots: Spot[]) => spots.reduce((sum, { y }) => sum + y, 0) / spots.length;
  const sorted = [...column].sort((a, b) => a.y - b.y);
  const before = middle(sorted);
  sorted.forEach((spot, index) => { if (index > 0) spot.y = Math.max(spot.y, sorted[index - 1].y + LABEL_HEIGHT); });
  const shift = middle(sorted) - before;
  sorted.forEach((spot) => { spot.y -= shift; });
}

/** Places one label per slice beside the ring, at the height of the slice's middle. Heights count from the centre. */
export function labelSpots(slices: Slice[], radius: number): Spot[] {
  const spots = slices.map(({ start, share }): Spot => {
    const turn = (start + share / 2) / 100;
    return { side: turn < 0.5 ? 1 : -1, y: -radius * Math.cos(turn * 2 * Math.PI) };
  });
  for (const side of [1, -1]) {
    const column = spots.filter((spot) => spot.side === side);
    if (column.length > 0) spread(column);
  }
  return spots;
}
