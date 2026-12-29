import { DndContext, DragOverlay } from "@dnd-kit/core";
import { useCallback, useMemo } from "react";
import { useLocation } from "react-router";
import type { Status, Task } from "@/api/types";
import { STATUSES } from "@/components/ui";
import styles from "./Board.module.css";
import { BoardColumn } from "./BoardColumn";
import { HeldCard } from "./CardContent";
import { findTarget, useBoardSensors } from "./dragSetup";
import type { Move } from "./placement";
import { useBoardDrag } from "./useBoardDrag";
import { useDragMessages } from "./useDragMessages";

const INSTRUCTIONS = {
  draggable: "Press space to pick up the task. Use the arrow keys to move it. Press space again to drop it, or escape to cancel.",
};

/** Splits the ordered list into one list per status. */
function byStatus(tasks: Task[]): Record<Status, Task[]> {
  const columns: Record<Status, Task[]> = { todo: [], in_progress: [], in_review: [], done: [] };
  for (const task of tasks) columns[task.status].push(task);
  return columns;
}

/** The kanban board. Calls onMove once for each finished drag or status change. */
export function Board({ tasks, onMove }: { tasks: Task[]; onMove: (move: Move) => void }) {
  const { search } = useLocation();
  const sensors = useBoardSensors();
  const { shown, held, handlers } = useBoardDrag(tasks, onMove);
  const announcements = useDragMessages(shown);
  const columns = useMemo(() => byStatus(shown), [shown]);
  const changeStatus = useCallback((taskId: string, status: Status) => onMove({ taskId, status }), [onMove]);

  return (
    <DndContext
      sensors={sensors} collisionDetection={findTarget} {...handlers}
      accessibility={{ announcements, screenReaderInstructions: INSTRUCTIONS }}
    >
      <div className={styles.board} data-testid="board">
        {STATUSES.map((status) => (
          <BoardColumn key={status} status={status} tasks={columns[status]} search={search} onStatus={changeStatus} />
        ))}
      </div>
      <DragOverlay dropAnimation={null}>{held && <HeldCard task={held} />}</DragOverlay>
    </DndContext>
  );
}
