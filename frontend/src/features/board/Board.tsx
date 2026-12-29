import { DndContext, DragOverlay } from "@dnd-kit/core";
import { useCallback, useMemo, useState } from "react";
import { useLocation } from "react-router";
import { useStatusBook } from "@/api/statuses";
import type { Status, StatusInfo, Task } from "@/api/types";
import { Icon } from "@/components/ui";
import styles from "./Board.module.css";
import { BoardColumn } from "./BoardColumn";
import { HeldCard } from "./CardContent";
import { findTarget, useBoardSensors } from "./dragSetup";
import type { Move } from "./placement";
import { AddStatusDialog, EditStatusDialog } from "./StatusDialogs";
import { useBoardDrag } from "./useBoardDrag";
import { useDragMessages } from "./useDragMessages";

const INSTRUCTIONS = {
  draggable: "Press space to pick up the task. Use the arrow keys to move it. Press space again to drop it, or escape to cancel.",
};
const NO_TASKS: Task[] = [];

/** Splits the ordered list into one list per status. */
function byStatus(tasks: Task[]): Map<Status, Task[]> {
  const columns = new Map<Status, Task[]>();
  for (const task of tasks) {
    const column = columns.get(task.status);
    if (column) column.push(task);
    else columns.set(task.status, [task]);
  }
  return columns;
}

/** Stands in for a status that was added after the list was loaded, so that its tasks are not hidden. */
const unlisted = (key: Status, name: string): StatusInfo => ({ key, name, category: "active", position: Infinity, built_in: false });

interface Props {
  tasks: Task[];
  statuses: StatusInfo[];
  canEdit: boolean;
  onMove: (move: Move) => void;
}

/** The kanban board with one column per status. Calls onMove once for each finished drag or status change. */
export function Board({ tasks, statuses, canEdit, onMove }: Props) {
  const { search } = useLocation();
  const { options, nameOf } = useStatusBook();
  const [dialog, setDialog] = useState<StatusInfo | "add" | null>(null);
  const sensors = useBoardSensors();
  const { shown, held, handlers } = useBoardDrag(tasks, onMove);
  const announcements = useDragMessages(shown);
  const columns = useMemo(() => byStatus(shown), [shown]);
  const changeStatus = useCallback((taskId: string, status: Status) => onMove({ taskId, status }), [onMove]);
  const close = () => setDialog(null);

  return (
    <>
      <DndContext
        sensors={sensors} collisionDetection={findTarget} {...handlers}
        accessibility={{ announcements, screenReaderInstructions: INSTRUCTIONS }}
      >
        <div className={styles.board} data-testid="board">
          {statuses.map((status) => (
            <BoardColumn
              key={status.key} status={status} tasks={columns.get(status.key) ?? NO_TASKS} search={search}
              statusOptions={options} onStatus={changeStatus} onEdit={canEdit ? setDialog : undefined}
            />
          ))}
          {[...columns].filter(([key]) => !statuses.some((status) => status.key === key)).map(([key, group]) => (
            <BoardColumn
              key={key} status={unlisted(key, nameOf(key))} tasks={group} search={search} statusOptions={options} onStatus={changeStatus}
            />
          ))}
          {canEdit && <button type="button" className={styles.add} onClick={() => setDialog("add")}><Icon name="plus" size={16} />Add status</button>}
        </div>
        <DragOverlay dropAnimation={null}>{held && <HeldCard task={held} />}</DragOverlay>
      </DndContext>
      {dialog === "add" && <AddStatusDialog onClose={close} />}
      {dialog && dialog !== "add" && <EditStatusDialog status={dialog} statuses={statuses} onClose={close} />}
    </>
  );
}
