import type { Progress } from "@/api/types";
import { ChartCard } from "./ChartCard";
import { LinesChart, type LineInfo } from "./LinesChart";
import { priorityBars, shortDate, sumDays } from "./reportData";
import styles from "./reports.module.css";
import { SharesCard } from "./SharesCard";
import { StatusCharts } from "./StatusCharts";

const LINES: LineInfo[] = [{ key: "created", label: "Created", dashed: true }, { key: "completed", label: "Completed" }];

/** Shows the status, priority and daily charts for one set of progress numbers. */
export function ProgressCharts({ progress }: { progress: Progress }) {
  const { created, completed } = sumDays(progress.daily);
  const days = progress.daily.map((day) => ({ ...day, label: shortDate(day.date) }));
  return (
    <>
      <StatusCharts counts={progress.by_status} />
      <SharesCard title="Tasks by priority" summary="All tasks, done and open." first="Priority" bars={priorityBars(progress.by_priority)} />
      <ChartCard wide title="Last 30 days" summary={`${created} created and ${completed} completed. Days are in UTC.`}
        head={["Day", "Created", "Completed"]} rows={days.map((day) => [day.label, day.created, day.completed])}>
        {created + completed > 0
          ? <LinesChart name="Tasks created and completed per day" points={days} lines={LINES} />
          : <p className={styles.chartEmpty}>Nothing was created or completed in the last 30 days.</p>}
      </ChartCard>
    </>
  );
}
