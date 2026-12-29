import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { ApiError, request } from "./client";
import { fetchList } from "./teams";
import type { CreatedInvite, Invite, Role, User } from "./types";

export interface NewInvite { email: string; full_name: string; role: Role; team_ids: string[] }
export type InvitePreview = Pick<User, "email" | "full_name">;

const PENDING = ["invites", "pending"];
const REFUSED = [400, 404, 409, 410];

/** True when the API refused the invite itself, not when the network or server failed. */
export const isDeadInvite = (error: unknown): boolean => error instanceof ApiError && REFUSED.includes(error.status);

/** True when the API refused the chosen password, so the link still works. */
export const isBadPassword = (error: unknown): boolean => error instanceof ApiError && error.code === "validation_error";

/** True when the invited email already has an account. */
export const hasAccount = (error: unknown): boolean => error instanceof ApiError && error.status === 409;

/** True when nobody knows if the request worked: no answer, a server failure, or an unreadable answer. */
export const hasNoAnswer = (error: unknown): boolean =>
  error instanceof ApiError && (error.status < 400 || error.status >= 500);

/** Loads the invites nobody has accepted yet. Admin only. */
export const useInvites = () => useQuery({
  queryKey: PENDING,
  queryFn: ({ signal }) => fetchList<Invite>("/invites", "invites", signal),
});

/** Creates an invite. The result holds the one-time token, so it is dropped from memory after use. */
export function useCreateInvite() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (invite: NewInvite) => request<CreatedInvite>("POST", "/invites", invite),
    onSuccess: () => { void client.invalidateQueries({ queryKey: PENDING }); },
    gcTime: 0,
  });
}

/** Cancels a pending invite by ID, then refreshes the list. */
export function useCancelInvite() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: (id: string) => request<void>("DELETE", `/invites/${id}`),
    onSuccess: () => client.invalidateQueries({ queryKey: PENDING }),
  });
}

/** Loads the name and email behind an invite token. Skipped while the token is empty. */
export const useInvitePreview = (token: string) => useQuery({
  queryKey: ["invites", "preview", token],
  queryFn: ({ signal }) => request<InvitePreview>("POST", "/invites/preview", { token }, signal),
  enabled: token !== "",
  gcTime: 0,
  staleTime: Infinity,
});

/** Creates the account behind an invite token with the chosen password. */
export const useAcceptInvite = () => useMutation({
  mutationFn: (input: { token: string; password: string }) => request<User>("POST", "/invites/accept", input),
  gcTime: 0,
});
