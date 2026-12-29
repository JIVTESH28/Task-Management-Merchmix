import { useBurndown, type ReportScope } from "@/api/performance";
import { Dimmed, ErrorState, Skeleton } from "@/components/ui";
import { burndownPoints } from "./burndown";
import { ChartCard } from "./ChartCard";
import { LinesChart, type LineInfo } from "./LinesChart";
import styles from "./reports.module.css";

const LINES: LineInfo[] = [{ key: "remaining", label: "Open tasks" }, { key: "ideal", label: "Ideal pace", dashed: true }];

/** Shows how many tasks were open at the end of each day, against an even pace to zero. */
export function BurndownCard({ scope }: { scope: ReportScope }) {
  const { data, error, isPlaceholderData, refetch } = useBurndown(scope);
  if (error && !data) return <ErrorState error={error} onRetry={() => void refetch()} />;
  if (!data) return <Skeleton variant="chart" label="Loading burndown" />;
  const points = burndownPoints(data.days);
  const rows = data.days.map(({ added, completed }, index) => [points[index].label, points[index].remaining, points[index].ideal, added, completed]);
  return (
    <Dimmed when={isPlaceholderData}>
      <ChartCard title="Burndown" summary="Open tasks at the end of each day. Days are in UTC." head={["Day", "Open tasks", "Ideal pace", "Added", "Finished"]} rows={rows}>
        {data.days.some(({ remaining, completed }) => remaining + completed > 0)
          ? <LinesChart name="Open tasks per day" points={points} lines={LINES} />
          : <p className={styles.chartEmpty}>There were no open tasks in this period.</p>}
      </ChartCard>
    </Dimmed>
  );
}
