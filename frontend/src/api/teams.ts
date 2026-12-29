import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { ApiError, request } from "./client";
import { BOARDS } from "./taskCache";
import type { Team, User } from "./types";

const TEAM_LIST = ["teams", "list"];
const PEOPLE = ["teams", "people"];

/** Builds the cache key of one team's members. */
const membersKey = (teamId: string) => ["teams", "members", teamId];

/** Returns the answer when all the named fields are lists. Throws ApiError otherwise. */
export function requireLists<T extends object>(data: T, ...fields: (keyof T)[]): T {
  if (fields.every((field) => Array.isArray(data[field]))) return data;
  throw new ApiError(200, "bad_response", "The server sent a list we could not read. Try again.");
}

/** Fetches a list stored under one field of the answer. Throws ApiError when the field is not a list. */
export async function fetchList<T>(path: string, field: string, signal: AbortSignal): Promise<T[]> {
  const data = await request<Record<string, T[]>>("GET", path, undefined, signal);
  return requireLists(data, field)[field];
}

/** Loads the teams the signed-in user can see. */
export const useTeams = () => useQuery({
  queryKey: TEAM_LIST,
  queryFn: ({ signal }) => fetchList<Team>("/teams", "teams", signal),
});

/** Loads the members of one team. */
export const useTeamMembers = (teamId: string) => useQuery({
  queryKey: membersKey(teamId),
  queryFn: ({ signal }) => fetchList<User>(`/teams/${teamId}/members`, "members", signal),
});

/** Loads every person with an account. Admin only. */
export const usePeople = () => useQuery({
  queryKey: PEOPLE,
  queryFn: ({ signal }) => fetchList<User>("/users", "users", signal),
});

/** Returns a function that marks the given cached lists as out of date and waits for fresh ones. */
function useRefresh(...queryKeys: string[][]) {
  const client = useQueryClient();
  return () => Promise.all(queryKeys.map((queryKey) => client.invalidateQueries({ queryKey })));
}

/** Creates a team from a name, then refreshes teams and boards. */
export const useCreateTeam = () => useMutation({
  mutationFn: (name: string) => request<Team>("POST", "/teams", { name }),
  onSuccess: useRefresh(TEAM_LIST, BOARDS),
});

/** Adds people to a team by user ID, then refreshes its members, its size and the boards. */
export const useAddMembers = (teamId: string) => useMutation({
  mutationFn: (userIds: string[]) => request<unknown>("POST", `/teams/${teamId}/members`, { user_ids: userIds }),
  onSuccess: useRefresh(membersKey(teamId), TEAM_LIST, BOARDS),
});

/** Removes one person from a team by user ID, then refreshes its members, its size and the boards. */
export const useRemoveMember = (teamId: string) => useMutation({
  mutationFn: (userId: string) => request<void>("DELETE", `/teams/${teamId}/members/${userId}`),
  onSuccess: useRefresh(membersKey(teamId), TEAM_LIST, BOARDS),
});
