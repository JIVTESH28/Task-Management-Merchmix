import { keepPreviousData, queryOptions, useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { request } from "./client";
import { MY_TASKS, TASK_PAGES, refreshTasks, storeTask, taskKey } from "./taskCache";
import type { LinkKind, MyTasks, Priority, Status, Task, TaskDetail, TaskLink, TaskPage } from "./types";

export const PAGE_SIZE = 25;

export interface NewTask {
  title: string;
  description?: string;
  priority?: Priority;
  board_id?: string;
  parent_id?: string;
  start_date?: string | null;
  due_date?: string | null;
}

export type TaskChanges = Partial<Pick<Task, "title" | "description" | "status" | "priority" | "start_date" | "due_date">>;

/** Loads the tasks assigned to the signed-in user, and whether they came from the cache. */
export const useMyTasks = () => useQuery({
  queryKey: MY_TASKS,
  queryFn: ({ signal }) => request<MyTasks>("GET", "/tasks/view-my-tasks", undefined, signal),
});

/** Describes the query for one page of all tasks, counted from 0. */
export const taskPage = (page: number) => queryOptions({
  queryKey: [...TASK_PAGES, page],
  queryFn: ({ signal }) => request<TaskPage>("GET", `/tasks?limit=${PAGE_SIZE}&offset=${page * PAGE_SIZE}`, undefined, signal),
});

/** Loads one page of all tasks. Keeps the old page on screen while the next loads. */
export const useTaskPage = (page: number) => useQuery({ ...taskPage(page), placeholderData: keepPreviousData });

/** Describes the query for one task with its parent, subtasks and links. */
export const taskDetail = (id: string) => queryOptions({
  queryKey: taskKey(id),
  queryFn: ({ signal }) => request<TaskDetail>("GET", `/tasks/${id}`, undefined, signal),
});

/** Loads one task with its parent, subtasks and links. */
export const useTaskDetail = (id: string) => useQuery(taskDetail(id));

/** Creates a task or subtask. Admin only on the server. */
export function useCreateTask() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (task: NewTask) => request<Task>("POST", "/tasks", task),
    onSuccess: () => refreshTasks(client),
  });
}

/** Changes fields of one task. Changes to the same task are sent one after another. */
export function useUpdateTask(id: string) {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (changes: TaskChanges) => request<Task>("PATCH", `/tasks/${id}`, changes),
    scope: { id: `task-${id}` },
    onSuccess: (task) => storeTask(client, task),
    onSettled: () => refreshTasks(client),
  });
}

/** Assigns tasks to one person. Either all are assigned or none. */
export function useAssignTasks() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (input: { task_ids: string[]; assignee_email: string }) =>
      request<{ tasks: Task[]; assigned_count: number }>("POST", "/tasks/assign", input),
    onSuccess: ({ tasks }) => tasks.forEach((task) => storeTask(client, task)),
    onSettled: () => refreshTasks(client),
  });
}

/** Deletes a task and its subtasks. */
export function useDeleteTask(id: string) {
  const client = useQueryClient();
  return useMutation({
    mutationFn: () => request<void>("DELETE", `/tasks/${id}`),
    onSuccess: () => refreshTasks(client, id),
  });
}

/** Links two tasks: `from` blocks, relates to or duplicates `to`. */
export function useAddLink() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: ({ from, to, kind }: { from: string; to: string; kind: LinkKind }) =>
      request<TaskLink>("POST", `/tasks/${from}/links`, { target_id: to, kind }),
    onSuccess: () => refreshTasks(client),
  });
}

/** Removes a link by its ID, seen from one of its two tasks. */
export function useRemoveLink(taskId: string) {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (linkId: string) => request<void>("DELETE", `/tasks/${taskId}/links/${linkId}`),
    onSuccess: () => refreshTasks(client),
  });
}

/** Lists the unfinished tasks that block this one. `isDone` says whether a status counts as done. */
export const openBlockers = ({ links }: TaskDetail, isDone: (status: Status) => boolean | undefined) =>
  links.filter(({ relation, task }) => relation === "blocked_by" && isDone(task.status) === false).map(({ task }) => task);
