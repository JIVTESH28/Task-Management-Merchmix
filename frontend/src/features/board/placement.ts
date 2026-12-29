import type { Status, Task } from "@/api/types";

/** Where a task goes: a column, and the tasks directly above and below it. */
export interface Move {
  taskId: string;
  status: Status;
  afterId?: string;
  beforeId?: string;
}

type Placed = Pick<Task, "id" | "status">;

/** Returns the list with the moved task in its new place. Without a known neighbour it goes to the end of the column. */
export function applyMove<T extends Placed>(tasks: T[], { taskId, status, afterId, beforeId }: Move): T[] {
  const task = tasks.find(({ id }) => id === taskId);
  if (!task) return tasks;
  const rest = tasks.filter(({ id }) => id !== taskId);
  const indexIn = (id: string | undefined) => rest.findIndex((other) => other.id === id && other.status === status);
  const above = indexIn(afterId);
  const below = indexIn(beforeId);
  const index = above >= 0 ? above + 1 : below >= 0 ? below : rest.length;
  return rest.toSpliced(index, 0, { ...task, status });
}

/** Describes a task's current place as a Move, so that it can be sent to the server. */
export function placeOf(tasks: Placed[], taskId: string): Move | null {
  const task = tasks.find(({ id }) => id === taskId);
  if (!task) return null;
  const column = tasks.filter(({ status }) => status === task.status);
  const index = column.indexOf(task);
  return { taskId, status: task.status, afterId: column[index - 1]?.id, beforeId: column[index + 1]?.id };
}

/** True when both moves put the task in the same place. */
export const samePlace = (a: Move | null, b: Move | null) =>
  a?.status === b?.status && a?.afterId === b?.afterId && a?.beforeId === b?.beforeId;

/** Moves a dragged task into the column it is over. `below` says it hangs past the middle of the card there. */
export function enterColumn<T extends Placed>(tasks: T[], taskId: string, status: Status, overId: string | null, below: boolean): T[] {
  if (tasks.find(({ id }) => id === taskId)?.status === status) return tasks;
  const neighbour = overId === null ? {} : below ? { afterId: overId } : { beforeId: overId };
  return applyMove(tasks, { taskId, status, ...neighbour });
}

/** Puts a dragged task in the place of the card it was dropped on, within one column. */
export function dropOn<T extends Placed>(tasks: T[], taskId: string, overId: string): T[] {
  const from = tasks.findIndex(({ id }) => id === taskId);
  const to = tasks.findIndex(({ id }) => id === overId);
  if (from < 0 || to < 0 || from === to) return tasks;
  const { status } = tasks[to];
  return applyMove(tasks, { taskId, status, ...(from < to ? { afterId: overId } : { beforeId: overId }) });
}
