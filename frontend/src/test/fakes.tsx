import { QueryClientProvider, type QueryClient } from "@tanstack/react-query";
import { StrictMode, useState, type ReactNode } from "react";
import { MemoryRouter } from "react-router";
import type { Session, StatusInfo, Task } from "@/api/types";
import { createQueryClient } from "@/app/queryClient";
import { ToastProvider } from "@/components/ui";

/** The four built-in statuses, as the API returns them. */
export const STATUSES: StatusInfo[] = [
  { key: "todo", name: "To do", category: "todo", position: 1, built_in: true },
  { key: "in_progress", name: "In progress", category: "active", position: 2, built_in: true },
  { key: "in_review", name: "In review", category: "active", position: 3, built_in: true },
  { key: "done", name: "Done", category: "done", position: 4, built_in: true },
];

/** Builds a task with sensible values. `fields` replaces some of them. */
export const makeTask = (id: string, fields: Partial<Task> = {}): Task => ({
  id, title: `Task ${id}`, description: "", status: "todo", priority: "medium", assigned_to: null, assigned_to_name: null,
  board_id: "b1", parent_id: null, start_date: null, due_date: null, completed_at: null, position: 0,
  subtask_count: 0, subtasks_done: 0, created_at: "2026-12-29T10:00:00Z", updated_at: "2026-12-29T10:00:00Z", ...fields,
});

/** Builds a session for a user ID with its own access token. */
export const makeSession = (id = "u1", token = "token-1"): Session => ({
  access_token: token, token_type: "Bearer", expires_in_seconds: 900,
  user: { id, full_name: "Test Person", email: `${id}@example.com`, role: "admin" },
});

/** Builds a JSON response. */
export const json = (body: unknown, status = 200, headers: Record<string, string> = {}) =>
  new Response(JSON.stringify(body), { status, headers });

/** Builds an error response in the API's shape. */
export const failure = (status: number, code: string, headers?: Record<string, string>) =>
  json({ error: { code, message: `Failed with ${code}` } }, status, headers);

/** Wraps a component in strict mode with the providers most components need. Pass `client` to clear or fill its cache. */
export function Providers({ page, client: given, children }: { page?: string; client?: QueryClient; children: ReactNode }) {
  const [client] = useState(() => given ?? createQueryClient());
  return (
    <StrictMode>
      <QueryClientProvider client={client}>
        <MemoryRouter><ToastProvider page={page}>{children}</ToastProvider></MemoryRouter>
      </QueryClientProvider>
    </StrictMode>
  );
}
