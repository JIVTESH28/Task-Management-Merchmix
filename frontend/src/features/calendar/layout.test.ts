import { expect, test } from "vitest";
import { monthSpan, monthWeeks } from "@/components/planning/days";
import { makeTask } from "@/test/fakes";
import { agendaOn, hiddenOn, placeTasks, tasksOn, weekBars } from "./layout";

const WEEKS = monthWeeks("2026-12");
const VIEW = { from: WEEKS[0][0], to: WEEKS.at(-1)![6] };

/** Builds a task that runs between two days. */
const run = (id: string, start_date: string, due_date: string) => makeTask(id, { start_date, due_date });

test("cuts a long task into one bar per week", () => {
  const placed = placeTasks([run("a", "2026-12-05", "2026-12-15")], VIEW);
  const parts = WEEKS.flatMap((week) => weekBars(placed, week)).map(({ start, end, cutLeft, cutRight }) => [start, end, cutLeft, cutRight]);
  expect(parts).toEqual([[5, 6, false, true], [0, 6, true, true], [0, 1, true, false]]);
});

test("marks a task that goes on past the edges of the month view", () => {
  const [bar] = weekBars(placeTasks([run("a", "2026-01-01", "2027-12-31")], VIEW), WEEKS[0]);
  expect(bar).toMatchObject({ start: 0, end: 6, cutLeft: true, cutRight: true });
});

test("puts overlapping tasks in their own rows and reuses a free row", () => {
  const bars = weekBars(placeTasks([
    run("a", "2026-12-07", "2026-12-09"), run("b", "2026-12-08", "2026-12-08"), run("c", "2026-12-10", "2026-12-11"),
  ], VIEW), WEEKS[1]);
  expect(bars.map(({ task, lane }) => [task.id, lane])).toEqual([["a", 0], ["b", 1], ["c", 0]]);
});

test("counts what does not fit on a day and still lists all of it", () => {
  const placed = placeTasks(["a", "b", "c", "d", "e"].map((id) => run(id, "2026-12-08", "2026-12-08")), VIEW);
  const bars = weekBars(placed, WEEKS[1]);
  expect([hiddenOn(bars, 1), hiddenOn(bars, 2)]).toEqual([2, 0]);
  expect(tasksOn(placed, "2026-12-08")).toHaveLength(5);
});

test("the list view shows a long task on its first and last day of the month only", () => {
  const placed = placeTasks([run("a", "2026-11-20", "2026-12-15")], monthSpan("2026-12"));
  expect(["2026-12-01", "2026-12-02", "2026-12-15"].map((day) => agendaOn(placed, day).length)).toEqual([1, 0, 1]);
});
