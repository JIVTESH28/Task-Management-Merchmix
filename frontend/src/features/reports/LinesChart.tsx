import { CartesianGrid, Line, LineChart, ResponsiveContainer, Tooltip, XAxis, YAxis } from "recharts";
import { ChartTooltip } from "./ChartTooltip";
import { AXIS_TEXT, DASH, GRID, SERIES } from "./chartStyle";
import styles from "./reports.module.css";

const ACTIVE_DOT = { r: 4, stroke: "#fff", strokeWidth: 2 };

export interface LineInfo { key: string; label: string; dashed?: boolean }
interface LinesChartProps { name: string; points: { label: string }[]; lines: LineInfo[] }

/** Draws one line per series over the days on one scale, with a legend. A single day shows as dots. */
export function LinesChart({ name, points, lines }: LinesChartProps) {
  return (
    <div>
      <ul className={styles.chartLegend} aria-label="Lines">
        {lines.map(({ key, label, dashed }) => (
          <li key={key}><i style={{ borderTop: `2px ${dashed ? "dashed" : "solid"} ${dashed ? SERIES.second : SERIES.main}` }} />{label}</li>
        ))}
      </ul>
      <ResponsiveContainer width="100%" height={260}>
        <LineChart data={points} title={name} margin={{ top: 8, right: 12, bottom: 0, left: 0 }}>
          <CartesianGrid vertical={false} stroke={GRID} />
          <XAxis dataKey="label" tick={AXIS_TEXT} tickLine={false} axisLine={{ stroke: GRID }} tickMargin={10} minTickGap={28} interval="equidistantPreserveStart" height={36} />
          <YAxis allowDecimals={false} tick={AXIS_TEXT} tickLine={false} axisLine={false} width={36} />
          <Tooltip content={<ChartTooltip />} cursor={{ stroke: SERIES.second }} />
          {lines.map(({ key, label, dashed }) => (
            <Line
              key={key} dataKey={key} name={label.toLowerCase()} stroke={dashed ? SERIES.second : SERIES.main} strokeWidth={2}
              strokeDasharray={dashed ? DASH : undefined} dot={points.length === 1} activeDot={ACTIVE_DOT} isAnimationActive={false}
            />
          ))}
        </LineChart>
      </ResponsiveContainer>
    </div>
  );
}
