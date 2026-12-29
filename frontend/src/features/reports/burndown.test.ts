import { expect, test } from "vitest";
import { burndownPoints } from "./burndown";

/** Builds days in December with these open tasks. */
const days = (...remaining: number[]) =>
  remaining.map((count, index) => ({ date: `2026-12-0${index + 1}`, remaining: count, added: 0, completed: 0 }));

test("gives nothing for no days", () => expect(burndownPoints([])).toEqual([]));

test("starts the ideal pace at the real number when there is one day", () => {
  expect(burndownPoints(days(4))).toEqual([{ label: "1 Dec", remaining: 4, ideal: 4 }]);
});

test("runs the ideal pace in a straight line to zero, whatever really happened", () => {
  expect(burndownPoints(days(6, 7, 7, 2)).map(({ ideal }) => ideal)).toEqual([6, 4, 2, 0]);
});

test("stays at zero when there was nothing to do", () => {
  expect(burndownPoints(days(0, 0, 3)).map(({ ideal }) => ideal)).toEqual([0, 0, 0]);
});
