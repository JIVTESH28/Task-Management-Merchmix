import { Bar, BarChart, LabelList, ResponsiveContainer, Tooltip, XAxis, YAxis } from "recharts";
import { ChartTooltip } from "./ChartTooltip";
import { AXIS_TEXT, HOVER, SERIES } from "./chartStyle";
import { shorten, type Bar as BarData } from "./reportData";

const ROW_HEIGHT = 44;

/** Draws one horizontal bar per category with its count at the tip. */
export function BarsChart({ name, bars, labelWidth }: { name: string; bars: BarData[]; labelWidth: number }) {
  return (
    <div>
      <ResponsiveContainer width="100%" height={bars.length * ROW_HEIGHT}>
        <BarChart data={bars} layout="vertical" title={name} margin={{ top: 0, right: 40, bottom: 0, left: 0 }}>
          <XAxis type="number" hide domain={[0, "dataMax"]} />
          <YAxis type="category" dataKey="label" width={labelWidth} tickFormatter={(label: string) => shorten(label, Math.floor(labelWidth / 7))} axisLine={false} tickLine={false} tick={AXIS_TEXT} />
          <Tooltip content={<ChartTooltip />} cursor={{ fill: HOVER }} />
          <Bar dataKey="value" name="tasks" fill={SERIES.main} barSize={16} radius={[0, 4, 4, 0]} isAnimationActive={false}>
            <LabelList dataKey="value" position="right" offset={10} fill={SERIES.main} fontSize={14} />
          </Bar>
        </BarChart>
      </ResponsiveContainer>
    </div>
  );
}
