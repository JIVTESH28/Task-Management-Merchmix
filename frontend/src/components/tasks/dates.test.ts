import { expect, test } from "vitest";
import { dateOrderError, dueMark, formatDay, localDay } from "./dates";

const LATE_EVENING = new Date(2026, 11, 29, 23, 30);

test("uses the local calendar day, also just before midnight", () => {
  expect(localDay(LATE_EVENING)).toBe("2026-12-29");
});

test.each([
  ["2026-12-28", "overdue"], ["2026-12-29", "soon"], ["2027-01-05", "soon"], ["2027-01-06", null], [null, null],
])("marks a due date of %s as %s", (due_date, mark) => {
  expect(dueMark({ due_date, status: "todo" }, LATE_EVENING)).toBe(mark);
});

test("a finished task is never overdue", () => {
  expect(dueMark({ due_date: "2020-01-01", status: "done" }, LATE_EVENING)).toBeNull();
});

test("shows the year only when it differs", () => {
  expect(formatDay("2026-12-01", LATE_EVENING)).toBe("1 Dec");
  expect(formatDay("2027-01-05", LATE_EVENING)).toBe("5 Jan 2027");
});

test("refuses a due date before the start date", () => {
  expect(dateOrderError("2026-12-30", "2026-12-29")).toMatch(/cannot be before/);
  expect(dateOrderError("2026-12-29", "2026-12-29")).toBeNull();
  expect(dateOrderError("", "2026-12-29")).toBeNull();
});
