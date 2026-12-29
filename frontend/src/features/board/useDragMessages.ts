import type { Announcements, Over } from "@dnd-kit/core";
import { useMemo } from "react";
import { useStatusBook } from "@/api/statuses";
import type { Status, Task } from "@/api/types";
import { statusOfColumn } from "./dragSetup";

/** Names the column and position of a drop target in words. */
function describe(tasks: Task[], nameOf: (key: Status) => string, over: Over | null, activeId: string): string {
  const status = over && (statusOfColumn(String(over.id)) ?? tasks.find(({ id }) => id === over.id)?.status);
  if (!status) return "outside the board";
  const column = tasks.filter((task) => task.status === status);
  const position = Math.max(column.findIndex(({ id }) => id === over.id), 0) + 1;
  const size = column.some(({ id }) => id === activeId) ? column.length : column.length + 1;
  return `${nameOf(status)}, position ${position} of ${size}`;
}

/** Builds the messages a screen reader speaks during a drag. */
export function useDragMessages(tasks: Task[]): Announcements {
  const { nameOf } = useStatusBook();
  return useMemo(() => {
    const title = (id: string | number) => tasks.find((task) => task.id === id)?.title ?? "the task";
    return {
      onDragStart: ({ active }) => `Picked up ${title(active.id)}.`,
      onDragOver: ({ active, over }) => `${title(active.id)} is over ${describe(tasks, nameOf, over, String(active.id))}.`,
      onDragEnd: ({ active, over }) => `${title(active.id)} was dropped in ${describe(tasks, nameOf, over, String(active.id))}.`,
      onDragCancel: ({ active }) => `Moving ${title(active.id)} was cancelled.`,
    };
  }, [tasks, nameOf]);
}
