import { expect, test } from "vitest";
import { addDays, addMonths, daysBetween, isOverdue, longDay, monthSpan, monthWeeks, placeTask, weekday } from "./days";

test.each([
  ["2026-12-31", 1, "2027-01-01"], ["2028-02-28", 1, "2028-02-29"], ["2027-02-28", 1, "2027-03-01"],
  ["2028-03-01", -1, "2028-02-29"], ["2026-03-29", 1, "2026-03-30"], ["2026-10-25", 1, "2026-10-26"],
])("moves %s by %i to %s", (day, count, expected) => expect(addDays(day, count)).toBe(expected));

test("counts days over a leap day", () => {
  expect(daysBetween("2028-02-01", "2028-03-01")).toBe(29);
  expect(daysBetween("2027-02-01", "2027-03-01")).toBe(28);
});

test.each([["2026-12-29", 1], ["2026-12-28", 0], ["2027-01-03", 6], ["1969-12-29", 0]])(
  "gives %s the weekday %i", (day, expected) => expect(weekday(day)).toBe(expected),
);

test.each([["2026-12", 1, "2027-01"], ["2026-01", -1, "2025-12"], ["2026-03", -15, "2024-12"]])(
  "moves the month %s by %i to %s", (month, count, expected) => expect(addMonths(month, count)).toBe(expected),
);

test("spans months to their last day", () => {
  expect(monthSpan("2028-02")).toEqual({ from: "2028-02-01", to: "2028-02-29" });
  expect(monthSpan("2026-11", 3)).toEqual({ from: "2026-11-01", to: "2027-01-31" });
});

test.each([["2026-12", 5, "2026-11-30", "2027-01-03"], ["2027-02", 4, "2027-02-01", "2027-02-28"], ["2026-08", 6, "2026-07-27", "2026-09-06"]])(
  "covers %s with %i full weeks", (month, count, first, last) => {
    const weeks = monthWeeks(month);
    expect(weeks).toHaveLength(count);
    expect(weeks.every((week) => week.length === 7)).toBe(true);
    expect([weeks[0][0], weeks.at(-1)![6]]).toEqual([first, last]);
  },
);

test("names a day in full", () => expect(longDay("2026-02-05")).toBe("5 February 2026"));

const december = monthSpan("2026-12");
const none = { start_date: null, due_date: null, completed_at: null };

test.each([
  ["a range", { ...none, start_date: "2026-11-20", due_date: "2026-12-02" }, { from: "2026-11-20", to: "2026-12-02" }],
  ["only a due date", { ...none, due_date: "2026-12-05" }, { from: "2026-12-05", to: "2026-12-05" }],
  ["only a start date", { ...none, start_date: "2026-12-06" }, { from: "2026-12-06", to: "2026-12-06" }],
  ["no dates but finished", { ...none, completed_at: "2026-12-07T23:59:00Z" }, { from: "2026-12-07", to: "2026-12-07" }],
  ["dates elsewhere but finished here", { ...none, due_date: "2026-10-01", completed_at: "2026-12-08T00:00:00Z" }, { from: "2026-12-08", to: "2026-12-08" }],
  ["dates elsewhere", { ...none, due_date: "2027-01-01" }, null],
  ["nothing", none, null],
])("places a task with %s", (_name, task, expected) => expect(placeTask(task, december)).toEqual(expected));

test("only unfinished work can be overdue", () => {
  expect(isOverdue({ due_date: "2026-12-28", completed_at: null }, "2026-12-29")).toBe(true);
  expect(isOverdue({ due_date: "2026-12-29", completed_at: null }, "2026-12-29")).toBe(false);
  expect(isOverdue({ due_date: "2026-12-28", completed_at: "2026-12-29T08:00:00Z" }, "2026-12-29")).toBe(false);
});
