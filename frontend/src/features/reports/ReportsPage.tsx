import { useState } from "react";
import { useProgress, type ProgressFilter } from "@/api/reports";
import { useSession } from "@/app/session";
import { EmptyState, ErrorState, LoadingState, PageHeader } from "@/components/ui";
import { KeyNumbers } from "./KeyNumbers";
import { PeopleProgress } from "./PeopleProgress";
import { ProgressCharts } from "./ProgressCharts";
import { ReportFilters } from "./ReportFilters";
import styles from "./reports.module.css";

/** Loads and shows the numbers for one filter. Admins see everyone, staff see themselves. */
function ProgressResults({ filter, isAdmin }: { filter: ProgressFilter; isAdmin: boolean }) {
  const { data, error, isPending, isPlaceholderData, refetch } = useProgress(filter);
  if (isPending) return <LoadingState />;
  if (error && !data) return <ErrorState error={error} onRetry={() => void refetch()} />;
  const emptyText = isAdmin ? "Numbers appear once this selection has tasks." : "Numbers appear once a task is assigned to you.";
  return (
    <div className={styles.results} aria-busy={isPlaceholderData}>
      <KeyNumbers progress={data} />
      {data.total === 0
        ? <EmptyState title="No tasks here yet" text={emptyText} />
        : (
          <div className={styles.grid}>
            <ProgressCharts progress={data} />
            <PeopleProgress title={isAdmin ? "Progress per person" : "Your progress"} people={data.by_assignee} />
          </div>
        )}
    </div>
  );
}

/** The Progress page: filters, key numbers, charts and progress per person. */
export default function ReportsPage() {
  const [filter, setFilter] = useState<ProgressFilter>({ teamId: null, boardId: null });
  const isAdmin = useSession().user?.role === "admin";
  return (
    <>
      <PageHeader title="Progress" subtitle={isAdmin ? "How work is moving across teams." : "How your own tasks are moving."} />
      <ReportFilters filter={filter} onChange={setFilter} />
      <ProgressResults filter={filter} isAdmin={isAdmin} />
    </>
  );
}
