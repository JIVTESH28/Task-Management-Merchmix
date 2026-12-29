import { SERIES } from "./chartStyle";
import styles from "./reports.module.css";

interface TooltipEntry { dataKey?: unknown; name?: unknown; value?: unknown; color?: string }
interface ChartTooltipProps { active?: boolean; label?: unknown; payload?: readonly TooltipEntry[] }

/** Shows every value at the hovered or focused point, each with a key drawn like its series. */
export function ChartTooltip({ active, label, payload }: ChartTooltipProps) {
  if (!active || !payload?.length) return null;
  return (
    <div className={styles.chartTooltip}>
      <span>{String(label)}</span>
      {payload.map((entry) => (
        <div key={String(entry.dataKey)}>
          <i style={{ borderTopColor: entry.color, borderTopStyle: entry.color === SERIES.second ? "dashed" : "solid" }} />
          <strong>{String(entry.value)}</strong> {String(entry.name)}
        </div>
      ))}
    </div>
  );
}
