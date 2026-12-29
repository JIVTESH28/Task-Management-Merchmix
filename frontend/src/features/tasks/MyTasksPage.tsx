import { Outlet } from "react-router";
import { useMyTasks } from "@/api/tasks";
import { NewTaskButton } from "@/components/tasks/NewTaskButton";
import { TaskTable } from "@/components/tasks/TaskTable";
import { Button, Card, EmptyState, ErrorState, LoadingState, PageHeader } from "@/components/ui";

/** The signed-in user's tasks, with a note on whether they came from the cache or the database. */
export function MyTasksPage() {
  const { data, error, isFetching, refetch } = useMyTasks();
  const source = data?.cache.hit ? "cache" : "database";
  return (
    <>
      <PageHeader
        title="My tasks"
        subtitle={data && `${data.summary.total_assigned_tasks} assigned to you. Loaded from ${source}.`}
        actions={<>
          <Button onClick={() => void refetch()} loading={isFetching}>Refresh</Button>
          <NewTaskButton />
        </>}
      />
      {error && !data && <ErrorState error={error} onRetry={() => void refetch()} />}
      {!error && !data && <LoadingState label="Loading your tasks" />}
      {data?.tasks.length === 0 && <EmptyState title="No tasks yet" text="Tasks assigned to you will show up here." />}
      {data && data.tasks.length > 0 && <Card><TaskTable tasks={data.tasks} /></Card>}
      <Outlet />
    </>
  );
}
