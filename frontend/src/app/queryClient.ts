import { QueryClient } from "@tanstack/react-query";
import { ApiError } from "@/api/client";

const MAX_RETRIES = 2;
const BASE_DELAY_MS = 500;
const MAX_DELAY_MS = 8_000;
const GATEWAY_ERRORS = [502, 503, 504];

/** Says whether a failed read may be sent again without asking the user. */
export function shouldRetry(failureCount: number, error: unknown): boolean {
  if (failureCount >= MAX_RETRIES || !(error instanceof ApiError)) return false;
  return error.code === "network" || GATEWAY_ERRORS.includes(error.status);
}

/** Returns the wait before retry number `attempt` (from 0): it doubles each time and is spread by up to half. */
export function retryDelay(attempt: number): number {
  const full = Math.min(BASE_DELAY_MS * 2 ** attempt, MAX_DELAY_MS);
  return full / 2 + Math.random() * (full / 2);
}

/** Creates the query client with the retry rules every screen shares. Saves are never retried. */
export const createQueryClient = () =>
  new QueryClient({
    defaultOptions: {
      // "always" lets requests fail with a visible error while offline. The default would wait silently.
      queries: { retry: shouldRetry, retryDelay, staleTime: 10_000, networkMode: "always", refetchOnReconnect: true },
      mutations: { retry: false, networkMode: "always" },
    },
  });
