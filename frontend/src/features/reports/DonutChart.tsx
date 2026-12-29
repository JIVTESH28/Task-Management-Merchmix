import { shorten, type Bar } from "./reportData";
import { labelSpots, LABEL_HEIGHT, toSlices } from "./donut";
import styles from "./reports.module.css";

const WIDTH = 340;
const RADIUS = 56;
const THICKNESS = 24;
const OUTER = RADIUS + THICKNESS / 2;
const LABEL_X = OUTER + 18;
const LABEL_LENGTH = 13;
const GAP_PERCENT = 1;
const SMALLEST_ARC = 0.4;

/** Draws the parts of a whole as a ring with the total in the middle. Each slice has its name, number and percent beside it. */
export function DonutChart({ name, bars }: { name: string; bars: Bar[] }) {
  const slices = toSlices(bars);
  const total = slices.reduce((sum, { value }) => sum + value, 0);
  const spots = labelSpots(slices, OUTER);
  const top = Math.min(-OUTER, ...spots.map(({ y }) => y - LABEL_HEIGHT / 2)) - 4;
  const bottom = Math.max(OUTER, ...spots.map(({ y }) => y + LABEL_HEIGHT / 2)) + 4;
  const gap = slices.length > 1 ? GAP_PERCENT : 0;
  return (
    <svg className={styles.donut} viewBox={`${-WIDTH / 2} ${top} ${WIDTH} ${bottom - top}`} role="img" aria-label={`${name}, ${total} in total`}>
      {total === 0 && <circle r={RADIUS} fill="none" stroke="#e8e8e8" strokeWidth={THICKNESS} />}
      {slices.map(({ label, value, start, share, percent, shade }, index) => {
        const middle = ((start + share / 2) / 100) * 2 * Math.PI;
        const { side, y } = spots[index];
        return (
          <g key={label}>
            <title>{`${label}: ${value}, ${percent}%`}</title>
            <circle
              r={RADIUS} fill="none" stroke={shade} strokeWidth={THICKNESS} pathLength={100} transform="rotate(-90)"
              strokeDasharray={`${Math.max(share - gap, SMALLEST_ARC)} 100`} strokeDashoffset={-start}
            />
            <polyline points={`${OUTER * Math.sin(middle)},${-OUTER * Math.cos(middle)} ${side * (LABEL_X - 6)},${y}`} />
            <text x={side * LABEL_X} y={y - 2} textAnchor={side > 0 ? "start" : "end"}>{shorten(label, LABEL_LENGTH)}</text>
            <text x={side * LABEL_X} y={y + 13} textAnchor={side > 0 ? "start" : "end"} className={styles.donutNumber}>{value} · {percent}%</text>
          </g>
        );
      })}
      <text textAnchor="middle" y={5} className={styles.donutTotal}>{total}</text>
      <text textAnchor="middle" y={21} className={styles.donutNumber}>{total === 1 ? "task" : "tasks"}</text>
    </svg>
  );
}
