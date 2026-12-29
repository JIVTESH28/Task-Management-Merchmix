import { useState } from "react";
import { Outlet, useNavigate } from "react-router";
import { useBoardTasks } from "@/api/boards";
import type { Board as BoardInfo, Task } from "@/api/types";
import { useSession } from "@/app/session";
import { NewTaskButton } from "@/components/tasks/NewTaskButton";
import { TaskTable } from "@/components/tasks/TaskTable";
import { Button, Card, Dimmed, EmptyState, ErrorState, PageHeader, Skeleton } from "@/components/ui";
import { Board } from "./Board";
import { BoardToolbar } from "./BoardToolbar";
import { NewBoardDialog } from "./NewBoardDialog";
import { useBoardMoves } from "./useBoardMoves";
import { useBoardView } from "./useBoardView";

const NO_TASKS: Task[] = [];

/** Says how many tasks are shown, and when some were left out. */
const summary = (count: number, truncated: boolean) =>
  `${count} ${count === 1 ? "task" : "tasks"}${truncated ? ". Only the first 500 are shown. Use a filter to find others." : ""}`;

/** One board with its toolbar, as kanban columns or as a table. */
export function OpenBoard({ boards, boardId }: { boards: BoardInfo[]; boardId: string }) {
  const isAdmin = useSession().user?.role === "admin";
  const [creating, setCreating] = useState(false);
  const navigate = useNavigate();
  const view = useBoardView();
  const { data, error, refetch, isPlaceholderData } = useBoardTasks(boardId, view.filter);
  const { tasks, move } = useBoardMoves(boardId, view.filter, data?.tasks ?? NO_TASKS);
  const filtered = view.filter.person !== null || view.filter.priority !== null;

  /** Opens another board. */
  const open = (id: string) => void navigate(`/boards/${id}`);

  return (
    <>
      <PageHeader
        title={boards.find(({ id }) => id === boardId)?.name ?? "Board"}
        subtitle={data && summary(tasks.length, data.truncated)}
        actions={<>
          {isAdmin && <Button onClick={() => setCreating(true)}>New board</Button>}
          <NewTaskButton boardId={boardId} />
        </>}
      />
      <BoardToolbar boards={boards} boardId={boardId} onBoard={open} isAdmin={isAdmin} view={view} />
      {error && !data && <ErrorState error={error} onRetry={() => void refetch()} />}
      {!error && !data && <Skeleton variant="board" label="Loading board" />}
      {data && tasks.length === 0 && <NothingHere filtered={filtered} isAdmin={isAdmin} />}
      <Dimmed when={isPlaceholderData}>
        {tasks.length > 0 && view.isTable && <Card><TaskTable tasks={tasks} showAssignee /></Card>}
        {tasks.length > 0 && !view.isTable && <Board tasks={tasks} onMove={move} />}
      </Dimmed>
      <Outlet />
      {creating && <NewBoardDialog onClose={() => setCreating(false)} onCreated={open} />}
    </>
  );
}

/** Explains why a board shows no tasks and what to do. */
function NothingHere({ filtered, isAdmin }: { filtered: boolean; isAdmin: boolean }) {
  if (filtered) return <EmptyState title="No tasks match these filters" text="Choose another person or priority." />;
  return <EmptyState title="No tasks on this board" text={isAdmin ? "Create the first one with New task." : "Tasks assigned to you will show up here."} />;
}
