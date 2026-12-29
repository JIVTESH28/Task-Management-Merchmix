import { expect, test } from "vitest";
import { monthSpan } from "@/components/planning/days";
import { makeTask } from "@/test/fakes";
import { groupRows, monthsIn, position, ticks, timelineSpan } from "./timeline";

const FEBRUARY = monthSpan("2028-02");

test("shows a month or the calendar quarter around it", () => {
  expect(timelineSpan("2028-02", "month")).toEqual({ from: "2028-02-01", to: "2028-02-29" });
  expect(timelineSpan("2028-02", "quarter")).toEqual({ from: "2028-01-01", to: "2028-03-31" });
  expect(timelineSpan("2026-12", "quarter")).toEqual({ from: "2026-10-01", to: "2026-12-31" });
});

test.each([
  ["inside", "2028-02-28", "2028-02-29", { offset: 27, length: 2, cutLeft: false, cutRight: false }],
  ["across both edges", "2028-01-01", "2028-12-31", { offset: 0, length: 29, cutLeft: true, cutRight: true }],
  ["on one day", "2028-02-01", "2028-02-01", { offset: 0, length: 1, cutLeft: false, cutRight: false }],
  ["outside", "2028-03-01", "2028-03-02", null],
])("positions a bar %s", (_name, from, to, expected) => expect(position({ from, to }, FEBRUARY)).toEqual(expected));

test("labels every day of a month and the Mondays of a quarter", () => {
  expect(ticks(FEBRUARY, "month")).toHaveLength(29);
  expect(ticks(timelineSpan("2026-12", "quarter"), "quarter")[0]).toBe("2026-10-05");
});

test("counts the days of each month in a view", () => {
  expect(monthsIn(timelineSpan("2028-02", "quarter"))).toEqual([
    { month: "2028-01", days: 31 }, { month: "2028-02", days: 29 }, { month: "2028-03", days: 31 },
  ]);
});

test("puts subtasks under their parent and keeps one whose parent is not shown", () => {
  const due = (id: string, due_date: string, fields = {}) => makeTask(id, { due_date, ...fields });
  const groups = groupRows([
    due("late", "2028-02-20"), due("child", "2028-02-01", { parent_id: "late" }), due("early", "2028-02-02"),
    due("orphan", "2028-02-03", { parent_id: "gone" }), due("other", "2028-02-04", { board_id: "b2" }), due("outside", "2028-05-01"),
  ], [{ id: "b1", name: "Alpha", team_id: "t", team_name: "T" }, { id: "b2", name: "Beta", team_id: "t", team_name: "T" }], FEBRUARY);
  expect(groups.map(({ board, rows }) => [board.name, rows.map(({ task }) => task.id)])).toEqual([
    ["Alpha", ["early", "orphan", "late", "child"]], ["Beta", ["other"]],
  ]);
});
