import { QueryClientProvider } from "@tanstack/react-query";
import { act, render, screen } from "@testing-library/react";
import { StrictMode } from "react";
import { afterEach, beforeAll, beforeEach, expect, it, vi } from "vitest";
import { EVERYTHING } from "@/api/calendar";
import { createQueryClient } from "@/app/queryClient";
import { ScopeFilters } from "@/components/planning/ScopeFilters";
import { statusList } from "@/api/statuses";
import { STATUSES } from "@/test/fakes";
import { ProgressCharts } from "./ProgressCharts";

const observed = new Set<unknown>();
const listeners: string[] = [];

/** Counts live observers in place of the browser's own class. */
class CountingObserver {
  observe() { observed.add(this); }
  unobserve() {}
  disconnect() { observed.delete(this); }
}

/** Records listeners added to and removed from window and document. */
function trackListeners() {
  for (const target of [window, document]) {
    const { addEventListener: add, removeEventListener: remove } = target;
    vi.spyOn(target, "addEventListener").mockImplementation((...args: Parameters<typeof add>) => {
      listeners.push(args[0]);
      add.apply(target, args);
    });
    vi.spyOn(target, "removeEventListener").mockImplementation((...args: Parameters<typeof remove>) => {
      const index = listeners.indexOf(args[0]);
      if (index >= 0) listeners.splice(index, 1);
      remove.apply(target, args);
    });
  }
}

// React adds one selectionchange listener per document on first render and keeps it for good.
beforeAll(() => render(<i />).unmount());

beforeEach(() => {
  vi.stubGlobal("ResizeObserver", CountingObserver);
  trackListeners();
});

afterEach(() => {
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
  observed.clear();
  listeners.length = 0;
});

it("disconnects every chart's size observer and listener", () => {
  const progress = {
    total: 1, completed: 0, completion_percent: 0, overdue: 0, due_soon: 0,
    by_status: { todo: 1, in_progress: 0, in_review: 0, done: 0 }, by_priority: { low: 1, medium: 0, high: 0 },
    by_assignee: [], daily: [{ date: "2026-12-29", created: 1, completed: 0 }],
  };
  const client = createQueryClient();
  client.setQueryData(statusList.queryKey, STATUSES);
  const { unmount } = render(<StrictMode><QueryClientProvider client={client}><ProgressCharts progress={progress} /></QueryClientProvider></StrictMode>);
  expect(observed.size).toBeGreaterThan(0);
  unmount();
  expect(observed.size).toBe(0);
  client.clear();
  expect(listeners).toEqual([]);
});

it("cancels the filters' requests that are still waiting", async () => {
  const signals: AbortSignal[] = [];
  vi.stubGlobal("fetch", vi.fn((_url: string, init: RequestInit) => {
    signals.push(init.signal!);
    return new Promise((_resolve, reject) => init.signal!.addEventListener("abort", () => reject(init.signal!.reason)));
  }));
  const client = createQueryClient();
  const { unmount } = render(
    <StrictMode><QueryClientProvider client={client}>
      <ScopeFilters scope={EVERYTHING} onChange={() => {}} />
    </QueryClientProvider></StrictMode>,
  );
  expect(screen.getByRole("button", { name: /^Team/ })).toBeDisabled();
  expect(signals.length).toBeGreaterThan(0);
  await act(async () => unmount());
  expect(signals.every((signal) => signal.aborted)).toBe(true);
  client.clear();
});
