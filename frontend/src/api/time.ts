import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { request } from "./client";
import { refreshTasks, TASKS } from "./taskCache";
import { requireLists } from "./teams";
import type { TaskTime, TimeEntry } from "./types";

const TIMER = [...TASKS, "timer"];

export interface NewTime { work_date: string; minutes: number; note?: string }

/** Loads the signed-in user's running timer. `entry` is null when none is running. */
export const useTimer = () => useQuery({
  queryKey: TIMER,
  queryFn: ({ signal }) => request<{ entry: TimeEntry | null }>("GET", "/timer", undefined, signal),
});

/** Loads the time logged on one task. */
export const useTaskTime = (taskId: string) => useQuery({
  queryKey: [...TASKS, "time", taskId],
  queryFn: ({ signal }) => request<TaskTime>("GET", `/tasks/${taskId}/time`, undefined, signal).then((data) => requireLists(data, "entries")),
});

/** Starts a timer on a task. The server first stops and saves the user's other running timer. */
export function useStartTimer(taskId: string) {
  const client = useQueryClient();
  return useMutation({
    mutationFn: () => request<TimeEntry>("POST", `/tasks/${taskId}/timer`),
    onSuccess: (entry) => client.setQueryData(TIMER, { entry }),
    onSettled: () => refreshTasks(client),
  });
}

/** Stops and saves the running timer. */
export function useStopTimer() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: () => request<TimeEntry>("POST", "/timer/stop", {}),
    onSuccess: () => client.setQueryData(TIMER, { entry: null }),
    onSettled: () => refreshTasks(client),
  });
}

/** Adds time by hand to a task. */
export function useAddTime(taskId: string) {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (time: NewTime) => request<TimeEntry>("POST", `/tasks/${taskId}/time`, time),
    onSuccess: () => refreshTasks(client),
  });
}

/** Deletes one time entry by its ID. */
export function useDeleteTime() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (id: string) => request<void>("DELETE", `/time/${id}`),
    onSuccess: () => refreshTasks(client),
  });
}
