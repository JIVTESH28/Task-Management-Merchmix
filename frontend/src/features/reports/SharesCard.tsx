import { BarsChart } from "./BarsChart";
import { ChartCard } from "./ChartCard";
import { DonutChart } from "./DonutChart";
import type { Bar } from "./reportData";
import styles from "./reports.module.css";

interface SharesCardProps { title: string; summary: string; first: string; bars: Bar[] }

/** Shows task counts per category twice: as shares of the total and as bars to compare. */
export function SharesCard({ title, summary, first, bars }: SharesCardProps) {
  return (
    <ChartCard wide title={title} summary={summary} head={[first, "Tasks"]} rows={bars.map(({ label, value }) => [label, value])}>
      <div className={styles.pair}><DonutChart name={title} bars={bars} /><BarsChart name={title} bars={bars} labelWidth={110} /></div>
    </ChartCard>
  );
}
