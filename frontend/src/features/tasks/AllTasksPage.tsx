import { useState } from "react";
import { Outlet } from "react-router";
import { PAGE_SIZE, useTaskPage } from "@/api/tasks";
import { NewTaskButton } from "@/components/tasks/NewTaskButton";
import { TaskTable } from "@/components/tasks/TaskTable";
import { Card, EmptyState, ErrorState, LoadingState, PageHeader } from "@/components/ui";
import styles from "./AllTasksPage.module.css";
import { AssignBar } from "./AssignBar";
import { Pager } from "./Pager";

/** Every task, one page at a time, with a bar to assign the selected ones. Admin only. */
export function AllTasksPage() {
  const [page, setPage] = useState(0);
  const [chosen, setChosen] = useState<ReadonlySet<string>>(new Set());
  const { data, error, refetch } = useTaskPage(page);
  const visible = data?.tasks.filter(({ id }) => chosen.has(id)).map(({ id }) => id) ?? [];
  const pages = data ? Math.max(1, Math.ceil(data.total / PAGE_SIZE)) : 1;
  if (data && page >= pages) setPage(pages - 1);
  const clear = () => setChosen(new Set());

  return (
    <>
      <PageHeader title="All tasks" subtitle={data && `${data.total} ${data.total === 1 ? "task" : "tasks"}`} actions={<NewTaskButton />} />
      {error && !data && <ErrorState error={error} onRetry={() => void refetch()} />}
      {!error && !data && <LoadingState label="Loading tasks" />}
      {data?.total === 0 && <EmptyState title="No tasks yet" text="Create the first one with New task." />}
      {data && data.total > 0 && (
        <Card className={styles.card}>
          <AssignBar taskIds={visible} onAssigned={clear} />
          <TaskTable tasks={data.tasks} showAssignee selection={{ ids: new Set(visible), onChange: setChosen }} />
          <Pager page={page} pages={pages} onChange={(next) => {
            setPage(next);
            clear();
          }} />
        </Card>
      )}
      <Outlet />
    </>
  );
}
