import type { QueryClient } from "@tanstack/react-query";
import type { BoardTasks, MyTasks, Task, TaskDetail, TaskPage } from "./types";

export const TASKS = ["tasks"];
export const MY_TASKS = ["tasks", "mine"];
export const TASK_PAGES = ["tasks", "all"];
export const BOARDS = ["boards"];
export const BOARD_TASKS = ["boards", "tasks"];
export const REPORTS = ["reports"];

/** Builds the cache key of one task's details. */
export const taskKey = (id: string) => ["tasks", "detail", id];

/** Marks everything that shows tasks as out of date. `deletedId` is left alone, as it can no longer load. */
export function refreshTasks(client: QueryClient, deletedId?: string) {
  void client.invalidateQueries({ queryKey: TASKS, predicate: ({ queryKey }) => !deletedId || queryKey[2] !== deletedId });
  void client.invalidateQueries({ queryKey: BOARD_TASKS });
  void client.invalidateQueries({ queryKey: REPORTS });
}

/** Swaps in the newer copy of a task inside any cached list. */
const swapIn = <L extends { tasks: Task[] }>(task: Task) => (list: L | undefined) =>
  list && { ...list, tasks: list.tasks.map((old) => (old.id === task.id ? task : old)) };

/** Writes a saved task into every cached list and its details, so screens update before the refetch. */
export function storeTask(client: QueryClient, task: Task) {
  client.setQueryData(MY_TASKS, swapIn<MyTasks>(task));
  client.setQueriesData({ queryKey: TASK_PAGES }, swapIn<TaskPage>(task));
  client.setQueriesData({ queryKey: BOARD_TASKS }, swapIn<BoardTasks>(task));
  client.setQueryData(taskKey(task.id), (detail: TaskDetail | undefined) => detail && { ...detail, task });
}
