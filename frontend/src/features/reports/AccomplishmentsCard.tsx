import { useState } from "react";
import { ACCOMPLISHMENTS_PER_PAGE, useAccomplishments, type ReportScope } from "@/api/performance";
import type { Accomplishment } from "@/api/types";
import { formatMinutes } from "@/components/planning/duration";
import { TaskLink } from "@/components/planning/TaskLink";
import { formatDay } from "@/components/tasks/dates";
import { Button, Card, Dimmed, ErrorState, Icon, Skeleton } from "@/components/ui";
import styles from "./reports.module.css";

/** Lists finished tasks, newest first, one page at a time. */
export function AccomplishmentsCard({ scope }: { scope: ReportScope }) {
  const [page, setPage] = useState(0);
  const { data, error, isPlaceholderData, refetch } = useAccomplishments(scope, page);
  if (error && !data) return <ErrorState error={error} onRetry={() => void refetch()} />;
  if (!data) return <Skeleton variant="table" label="Loading accomplishments" />;
  const pages = Math.max(Math.ceil(data.total / ACCOMPLISHMENTS_PER_PAGE), 1);
  return (
    <Dimmed when={isPlaceholderData}>
      <section aria-label="Accomplishments">
        <Card>
          <div className={styles.card}>
            <header><h2>Accomplishments</h2><p className={styles.muted}>{data.total} finished in this period.</p></header>
            {data.total === 0 && <p className={styles.chartEmpty}>Finished tasks show here.</p>}
            <ul className={styles.done}>{data.items.map((item) => <DoneTask key={item.task.id} item={item} />)}</ul>
            {(pages > 1 || page > 0) && (
              <nav className={styles.pager} aria-label="Accomplishment pages">
                <Button disabled={page === 0} onClick={() => setPage(page - 1)}>Previous</Button>
                <span>Page {page + 1} of {pages}</span>
                <Button disabled={page + 1 >= pages} onClick={() => setPage(page + 1)}>Next</Button>
              </nav>
            )}
          </div>
        </Card>
      </section>
    </Dimmed>
  );
}

/** One finished task with its place, day, logged time and whether it was on time. */
function DoneTask({ item: { task, team_name, board_name, completed_at, on_time, minutes } }: { item: Accomplishment }) {
  return (
    <li>
      <Icon name="check" />
      <div>
        <TaskLink taskId={task.id}>{task.title}</TaskLink>
        <small>{team_name}, {board_name}. Finished {formatDay(completed_at.slice(0, 10))}{minutes > 0 && `, ${formatMinutes(minutes)} logged`}</small>
      </div>
      <span data-late={on_time === false || undefined}>{on_time === null ? "No due date" : on_time ? "On time" : "Late"}</span>
    </li>
  );
}
