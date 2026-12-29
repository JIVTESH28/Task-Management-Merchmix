import { keepPreviousData, useQueries, useQuery } from "@tanstack/react-query";
import { boardTasksKey } from "./boards";
import { request } from "./client";
import { TASKS } from "./taskCache";
import { requireLists } from "./teams";
import type { BoardTasks, Calendar } from "./types";

/** Whose tasks to show. Null means all that the signed-in user may see. */
export interface Scope { teamId: string | null; boardId: string | null; person: string | null }
export const EVERYTHING: Scope = { teamId: null, boardId: null, person: null };

/** Builds a query string from the values that are set, such as "?from=2026-12-01&team_id=1". */
export function queryString(values: Record<string, string | number | null>): string {
  const params = new URLSearchParams();
  for (const [name, value] of Object.entries(values)) if (value !== null) params.set(name, String(value));
  return params.size ? `?${params}` : "";
}

/** Loads the tasks and daily totals between two days. Keeps the old ones on screen while new ones load. */
export const useCalendar = ({ from, to }: { from: string; to: string }, { teamId, boardId, person }: Scope) => useQuery({
  queryKey: [...TASKS, "calendar", from, to, teamId, boardId, person],
  queryFn: ({ signal }) => request<Calendar>("GET", `/calendar${queryString({ from, to, team_id: teamId, board_id: boardId, assignee_email: person })}`, undefined, signal)
    .then((data) => requireLists(data, "tasks", "days")),
  placeholderData: keepPreviousData,
});

/** Loads the open tasks without any date from the given boards, one request per board. */
export const useUndatedTasks = (boardIds: string[], person: string | null) => useQueries({
  queries: boardIds.map((id) => ({
    queryKey: boardTasksKey(id, { person, priority: null }),
    queryFn: ({ signal }: { signal: AbortSignal }) =>
      request<BoardTasks>("GET", `/boards/${id}/tasks${queryString({ assignee_email: person })}`, undefined, signal),
  })),
  combine: (results) => ({
    tasks: results.flatMap(({ data }) => data?.tasks ?? []).filter((task) => !task.start_date && !task.due_date && !task.completed_at),
    isPending: results.some(({ isPending }) => isPending),
    error: results.find(({ error, data }) => error && !data)?.error ?? null,
    retry: () => results.filter(({ isError }) => isError).forEach(({ refetch }) => void refetch()),
  }),
});
