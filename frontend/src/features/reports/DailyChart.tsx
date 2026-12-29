import { CartesianGrid, Line, LineChart, ResponsiveContainer, Tooltip, XAxis, YAxis } from "recharts";
import { ChartTooltip } from "./ChartTooltip";
import { AXIS_TEXT, DASH, GRID, SERIES } from "./chartStyle";
import { shortDate, type Day } from "./reportData";
import styles from "./reports.module.css";

const ACTIVE_DOT = { r: 4, stroke: "#fff", strokeWidth: 2 };

/** Names both lines and shows how each one is drawn. */
function DailyLegend() {
  return (
    <ul className={styles.chartLegend} aria-label="Lines">
      <li><i style={{ borderTop: `2px dashed ${SERIES.second}` }} />Created</li>
      <li><i style={{ borderTop: `2px solid ${SERIES.main}` }} />Completed</li>
    </ul>
  );
}

/** Draws created and completed tasks per day as two lines on one scale. */
export function DailyChart({ name, days }: { name: string; days: Day[] }) {
  const data = days.map((day) => ({ ...day, label: shortDate(day.date) }));
  return (
    <div>
      <DailyLegend />
      <ResponsiveContainer width="100%" height={260}>
        <LineChart data={data} title={name} margin={{ top: 8, right: 12, bottom: 0, left: 0 }}>
          <CartesianGrid vertical={false} stroke={GRID} />
          <XAxis dataKey="label" tick={AXIS_TEXT} tickLine={false} axisLine={{ stroke: GRID }} tickMargin={10} minTickGap={28} interval="equidistantPreserveStart" height={36} />
          <YAxis allowDecimals={false} tick={AXIS_TEXT} tickLine={false} axisLine={false} width={36} />
          <Tooltip content={<ChartTooltip />} cursor={{ stroke: SERIES.second }} />
          <Line dataKey="created" name="created" stroke={SERIES.second} strokeWidth={2} strokeDasharray={DASH} dot={false} activeDot={ACTIVE_DOT} isAnimationActive={false} />
          <Line dataKey="completed" name="completed" stroke={SERIES.main} strokeWidth={2} dot={false} activeDot={ACTIVE_DOT} isAnimationActive={false} />
        </LineChart>
      </ResponsiveContainer>
    </div>
  );
}
