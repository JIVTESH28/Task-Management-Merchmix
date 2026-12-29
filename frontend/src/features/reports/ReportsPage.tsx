import { useState } from "react";
import { EVERYTHING, type Scope } from "@/api/calendar";
import { useProgress, type ProgressFilter } from "@/api/reports";
import { useSession } from "@/app/session";
import { ScopeFilters } from "@/components/planning/ScopeFilters";
import { Dimmed, EmptyState, ErrorState, PageHeader, Skeleton } from "@/components/ui";
import { KeyNumbers } from "./KeyNumbers";
import { PeopleProgress } from "./PeopleProgress";
import { ProgressCharts } from "./ProgressCharts";
import styles from "./reports.module.css";

/** Loads and shows the numbers for one filter. Admins see everyone, staff see themselves. */
function ProgressResults({ filter, isAdmin }: { filter: ProgressFilter; isAdmin: boolean }) {
  const { data, error, isPending, isPlaceholderData, refetch } = useProgress(filter);
  if (isPending) return <><Skeleton variant="cards" label="Loading progress" /><Skeleton variant="chart" label="Loading charts" /></>;
  if (error && !data) return <ErrorState error={error} onRetry={() => void refetch()} />;
  const emptyText = isAdmin ? "Numbers appear once this selection has tasks." : "Numbers appear once a task is assigned to you.";
  return (
    <Dimmed when={isPlaceholderData}>
      <div className={styles.results}>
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
    </Dimmed>
  );
}

/** The Progress page: filters, key numbers, charts and progress per person. */
export default function ReportsPage() {
  const [filter, setFilter] = useState<Scope>(EVERYTHING);
  const isAdmin = useSession().user?.role === "admin";
  return (
    <>
      <PageHeader title="Progress" subtitle={isAdmin ? "How work is moving across teams." : "How your own tasks are moving."} />
      <ScopeFilters scope={filter} onChange={setFilter} />
      <ProgressResults filter={filter} isAdmin={isAdmin} />
    </>
  );
}
