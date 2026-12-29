import { act, render, screen } from "@testing-library/react";
import { afterEach, beforeAll, beforeEach, expect, test } from "vitest";
import { trackLeaks } from "@/test/leaks";
import { Clock } from "./Clock";

let leaks: ReturnType<typeof trackLeaks>;

// React adds one selectionchange listener per document on first render and keeps it for good.
beforeAll(() => render(<i />).unmount());
beforeEach(() => { leaks = trackLeaks(); });
afterEach(() => leaks.restore());

test("the clock ticks from its start time and stops its interval when it leaves", async () => {
  const intervals = () => leaks.active().filter((name) => name.startsWith("interval"));
  const { unmount } = render(<Clock startedAt={new Date(Date.now() - 65_000).toISOString()} />);
  expect(screen.getByRole("timer")).toHaveTextContent("0:01:05");
  expect(intervals()).toHaveLength(1);
  await act(() => new Promise((resolve) => setTimeout(resolve, 1100)));
  expect(screen.getByRole("timer")).toHaveTextContent(/0:01:0[67]/);
  unmount();
  expect(intervals()).toEqual([]);
});
