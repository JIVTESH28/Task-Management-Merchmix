import { Navigate, useParams } from "react-router";
import { useBoards } from "@/api/boards";
import { EmptyState, ErrorState, PageHeader, Skeleton } from "@/components/ui";
import { OpenBoard } from "./OpenBoard";

/** Loads the boards and opens the one in the address, or the first one. */
export function BoardPage() {
  const { boardId } = useParams();
  const { data: boards, error, refetch } = useBoards();
  if (boards && boardId) return <OpenBoard key={boardId} boards={boards} boardId={boardId} />;
  if (boards && boards.length > 0) return <Navigate to={`/boards/${boards[0].id}`} replace />;
  return (
    <>
      <PageHeader title="Board" />
      {boards && <EmptyState title="No boards yet" text="Boards of your teams will show up here." />}
      {!boards && error && <ErrorState error={error} onRetry={() => void refetch()} />}
      {!boards && !error && <Skeleton variant="board" label="Loading boards" />}
    </>
  );
}
