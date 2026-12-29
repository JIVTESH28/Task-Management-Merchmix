import { keepPreviousData, useQuery } from "@tanstack/react-query";
import { ApiError, request } from "./client";
import type { Progress } from "./types";

export interface ProgressFilter { teamId: string | null; boardId: string | null }

/** Turns a filter into a query string such as "?team_id=1", or "" when nothing is chosen. */
export function progressQuery({ teamId, boardId }: ProgressFilter): string {
  const params = new URLSearchParams();
  if (teamId) params.set("team_id", teamId);
  if (boardId) params.set("board_id", boardId);
  return params.size ? `?${params}` : "";
}

/** Fetches the progress numbers for a filter. Throws ApiError when parts of the answer are missing. */
async function fetchProgress(filter: ProgressFilter, signal: AbortSignal): Promise<Progress> {
  const data = await request<Partial<Progress>>("GET", `/reports/progress${progressQuery(filter)}`, undefined, signal);
  const complete = data.by_status && data.by_priority && Array.isArray(data.by_assignee) && Array.isArray(data.daily);
  if (!complete) throw new ApiError(200, "bad_response", "The server sent progress numbers we could not read. Try again.");
  return data as Progress;
}

/** Loads the progress numbers for a filter. Keeps the previous numbers while new ones load. */
export const useProgress = (filter: ProgressFilter) => useQuery({
  queryKey: ["reports", "progress", filter.teamId, filter.boardId],
  queryFn: ({ signal }) => fetchProgress(filter, signal),
  placeholderData: keepPreviousData,
  staleTime: 0,
});
