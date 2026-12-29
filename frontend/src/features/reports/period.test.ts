import { expect, test } from "vitest";
import { lastDays, periodError } from "./period";

test("counts today as one of the last days", () => {
  expect(lastDays(7, "2026-01-03")).toEqual({ from: "2025-12-28", to: "2026-01-03" });
  expect(lastDays(30, "2028-03-01").from).toBe("2028-02-01");
});

test.each([
  ["", "2026-01-01", "Choose both dates."], ["2026-01-02", "2026-01-01", "The last day cannot be before the first day."],
  ["2028-01-01", "2028-12-31", null], ["2028-01-01", "2029-01-01", "Choose at most 366 days."],
])("checks the period %s to %s", (from, to, error) => expect(periodError({ from, to })).toBe(error));
