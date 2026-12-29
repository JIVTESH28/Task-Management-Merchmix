import { useQuery } from "@tanstack/react-query";
import { TASKS } from "./taskCache";
import { fetchList } from "./teams";
import type { TaskEvent } from "./types";

/** Loads the changes made to one task, newest first. */
export const useTaskHistory = (taskId: string) => useQuery({
  queryKey: [...TASKS, "history", taskId],
  queryFn: ({ signal }) => fetchList<TaskEvent>(`/tasks/${taskId}/history`, "events", signal),
});
