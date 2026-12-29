import type { Progress } from "@/api/types";
import { BarsChart } from "./BarsChart";
import { ChartCard } from "./ChartCard";
import { DailyChart } from "./DailyChart";
import { priorityBars, shortDate, statusBars, sumDays } from "./reportData";
import styles from "./reports.module.css";

/** Shows the status, priority and daily charts for one set of progress numbers. */
export function ProgressCharts({ progress }: { progress: Progress }) {
  const statuses = statusBars(progress.by_status);
  const priorities = priorityBars(progress.by_priority);
  const { created, completed } = sumDays(progress.daily);
  return (
    <>
      <ChartCard title="Tasks by status" summary="Where the work stands now." head={["Status", "Tasks"]}
        rows={statuses.map((bar) => [bar.label, bar.value])}>
        <BarsChart name="Tasks by status" bars={statuses} />
      </ChartCard>
      <ChartCard title="Tasks by priority" summary="All tasks, done and open." head={["Priority", "Tasks"]}
        rows={priorities.map((bar) => [bar.label, bar.value])}>
        <BarsChart name="Tasks by priority" bars={priorities} />
      </ChartCard>
      <ChartCard wide title="Last 30 days" summary={`${created} created and ${completed} completed. Days are in UTC.`}
        head={["Day", "Created", "Completed"]}
        rows={progress.daily.map((day) => [shortDate(day.date), day.created, day.completed])}>
        {created + completed > 0
          ? <DailyChart name="Tasks created and completed per day" days={progress.daily} />
          : <p className={styles.chartEmpty}>Nothing was created or completed in the last 30 days.</p>}
      </ChartCard>
    </>
  );
}
