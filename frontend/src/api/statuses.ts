import { queryOptions, useMutation, useQuery, useQueryClient, type QueryClient } from "@tanstack/react-query";
import { useMemo } from "react";
import { request } from "./client";
import { BOARD_TASKS, REPORTS } from "./taskCache";
import type { Status, StatusCategory, StatusInfo } from "./types";

const NONE: StatusInfo[] = [];

/** Describes the query for all statuses in board order. Every screen shares it. */
export const statusList = queryOptions({
  queryKey: ["statuses"],
  queryFn: ({ signal }) => request<{ statuses: StatusInfo[] }>("GET", "/statuses", undefined, signal).then((data) => data.statuses),
  staleTime: 60_000,
});

/** Loads all statuses in board order. */
export const useStatuses = () => useQuery(statusList);

/** Returns lookups for statuses: dropdown options, the name of a key, and whether it counts as done. */
export function useStatusBook() {
  const { data = NONE } = useStatuses();
  return useMemo(() => {
    const byKey = new Map(data.map((status) => [status.key, status]));
    return {
      options: data.map(({ key, name }) => ({ value: key, label: name })),
      nameOf: (key: Status) => byKey.get(key)?.name ?? key.replaceAll("_", " "),
      /** Undefined while the statuses are not loaded. */
      isDone: (key: Status) => byKey.get(key) && byKey.get(key)!.category === "done",
    };
  }, [data]);
}

/** Reloads everything that depends on the names or order of statuses. */
const refresh = (client: QueryClient) => {
  for (const queryKey of [statusList.queryKey, BOARD_TASKS, REPORTS]) void client.invalidateQueries({ queryKey });
};

/** Adds a status. It lands after the last one of its category. */
export function useAddStatus() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (status: { name: string; category: StatusCategory }) => request<StatusInfo>("POST", "/statuses", status),
    onSuccess: () => refresh(client),
  });
}

/** Renames a status or moves it in front of `before_key`. A null `before_key` moves it to the end. */
export function useChangeStatus(key: Status) {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (changes: { name?: string; before_key?: Status | null }) => request<StatusInfo>("PATCH", `/statuses/${encodeURIComponent(key)}`, changes),
    onSuccess: () => refresh(client),
  });
}

/** Deletes a status that no task uses. */
export function useRemoveStatus(key: Status) {
  const client = useQueryClient();
  return useMutation({
    mutationFn: () => request<void>("DELETE", `/statuses/${encodeURIComponent(key)}`),
    onSuccess: () => refresh(client),
  });
}
