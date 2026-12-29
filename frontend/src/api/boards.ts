import { keepPreviousData, queryOptions, useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { request } from "./client";
import { BOARD_TASKS, BOARDS } from "./taskCache";
import type { Board, BoardTasks, Priority, Status, Task } from "./types";

export const GENERAL_BOARD_ID = "00000000-0000-0000-0000-000000000001";

export interface BoardFilter {
  person: string | null;
  priority: Priority | null;
}

/** Turns a filter into a query string such as "?priority=high", or "" when nothing is chosen. */
function filterQuery({ person, priority }: BoardFilter): string {
  const params = new URLSearchParams();
  if (person) params.set("assignee_email", person);
  if (priority) params.set("priority", priority);
  return params.size ? `?${params}` : "";
}

/** Builds the cache key of one board's tasks under a filter. */
export const boardTasksKey = (boardId: string, { person, priority }: BoardFilter) => [...BOARD_TASKS, boardId, person, priority];

/** Describes the query for the boards the signed-in user can open. */
export const boardList = queryOptions({
  queryKey: [...BOARDS, "list"],
  queryFn: ({ signal }) => request<{ boards: Board[] }>("GET", "/boards", undefined, signal).then((data) => data.boards),
});

/** Loads the boards the signed-in user can open. */
export const useBoards = () => useQuery(boardList);

/** Loads a board with its tasks in column order. Skipped while the ID is empty. */
export const useBoardTasks = (boardId: string, filter: BoardFilter) => useQuery({
  queryKey: boardTasksKey(boardId, filter),
  queryFn: ({ signal }) => request<BoardTasks>("GET", `/boards/${boardId}/tasks${filterQuery(filter)}`, undefined, signal),
  placeholderData: (previous) => (previous?.board.id === boardId ? keepPreviousData(previous) : undefined),
  enabled: boardId !== "",
});

/** Creates a board in a team, then refreshes the board list. */
export function useCreateBoard() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (input: { team_id: string; name: string }) => request<Board>("POST", "/boards", input),
    onSuccess: () => { void client.invalidateQueries({ queryKey: [...BOARDS, "list"] }); },
  });
}

/** Puts a task in a column, between the tasks directly above (`after_id`) and below (`before_id`). */
export const moveTask = (id: string, target: { status: Status; before_id?: string; after_id?: string }) =>
  request<Task>("POST", `/tasks/${id}/move`, target);
