import { afterEach, expect, test, vi } from "vitest";
import { ApiError } from "@/api/client";
import { createQueryClient, retryDelay, shouldRetry } from "./queryClient";

const down = new ApiError(503, "unavailable", "Down");

afterEach(() => { vi.useRealTimers(); });

test("a read that gets a 503 and then an answer succeeds", async () => {
  vi.useFakeTimers();
  const read = vi.fn().mockRejectedValueOnce(down).mockResolvedValue("ok");
  const result = createQueryClient().fetchQuery({ queryKey: ["x"], queryFn: read, retry: shouldRetry });
  await vi.advanceTimersByTimeAsync(1000);
  await expect(result).resolves.toBe("ok");
  expect(read).toHaveBeenCalledTimes(2);
});

test("only network errors and gateway errors are retried, at most twice", () => {
  expect([0, 1, 2].map((count) => shouldRetry(count, down))).toEqual([true, true, false]);
  expect(shouldRetry(0, new ApiError(0, "network", ""))).toBe(true);
  expect(shouldRetry(0, new ApiError(0, "timeout", ""))).toBe(false);
  for (const status of [400, 401, 403, 404, 429, 500]) expect(shouldRetry(0, new ApiError(status, "x", ""))).toBe(false);
});

test("the wait grows and never passes its limit", () => {
  for (const [attempt, full] of [[0, 500], [1, 1000], [9, 8000]]) {
    expect(retryDelay(attempt)).toBeGreaterThanOrEqual(full / 2);
    expect(retryDelay(attempt)).toBeLessThanOrEqual(full);
  }
});

test("saves are never retried", () => {
  expect(createQueryClient().getDefaultOptions().mutations?.retry).toBe(false);
});
