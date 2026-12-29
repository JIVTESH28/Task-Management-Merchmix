import { useStatuses } from "@/api/statuses";
import type { Progress } from "@/api/types";
import { ErrorState, Skeleton } from "@/components/ui";
import { statusBars } from "./reportData";
import { SharesCard } from "./SharesCard";
import styles from "./reports.module.css";

/** Shows the tasks per status. It waits for the names and order of the statuses. */
export function StatusCharts({ counts }: { counts: Progress["by_status"] }) {
  const { data, error, refetch } = useStatuses();
  if (data) return <SharesCard title="Tasks by status" summary="Where the work stands now." first="Status" bars={statusBars(counts, data)} />;
  return (
    <div className={styles.wide}>
      {error ? <ErrorState error={error} onRetry={() => void refetch()} /> : <Skeleton variant="chart" label="Loading statuses" />}
    </div>
  );
}
