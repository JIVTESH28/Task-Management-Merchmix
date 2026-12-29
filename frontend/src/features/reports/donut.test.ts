import { expect, test } from "vitest";
import { LABEL_HEIGHT, labelSpots, toSlices } from "./donut";

const bars = (...values: number[]) => values.map((value, index) => ({ label: `S${index}`, value }));
const sum = (slices: { value: number }[]) => slices.reduce((total, { value }) => total + value, 0);

test("slices add up to the total and skip empty ones", () => {
  const slices = toSlices(bars(3, 0, 1));
  expect(slices.map(({ label, value, percent }) => [label, value, percent])).toEqual([["S0", 3, 75], ["S2", 1, 25]]);
});

test("keeps six named slices without an Other", () => {
  expect(toSlices(bars(1, 2, 3, 4, 5, 6)).map(({ label }) => label)).toEqual(["S0", "S1", "S2", "S3", "S4", "S5"]);
});

test("joins the smallest beyond six as Other, last, without losing a task", () => {
  const values = bars(9, 1, 8, 2, 7, 3, 6, 4, 5, 0, 1, 2);
  const slices = toSlices(values);
  expect(slices.map(({ label }) => label)).toEqual(["S0", "S2", "S4", "S6", "S7", "S8", "Other"]);
  expect(slices.at(-1)!.value).toBe(9);
  expect(sum(slices)).toBe(sum(values));
});

test("a status keeps its shade when another becomes empty", () => {
  expect(toSlices(bars(1, 1, 1))[2].shade).toBe(toSlices(bars(1, 0, 1))[1].shade);
});

test("gives no slices for no tasks", () => expect(toSlices(bars(0, 0))).toEqual([]));

test("keeps labels on one side at least a label apart", () => {
  const spots = labelSpots(toSlices(bars(90, 1, 1, 1, 1, 1, 1)), 60);
  for (const side of [1, -1]) {
    const ys = spots.filter((spot) => spot.side === side).map(({ y }) => y).sort((a, b) => a - b);
    ys.slice(1).forEach((y, index) => expect(y - ys[index]).toBeGreaterThanOrEqual(LABEL_HEIGHT - 1e-9));
  }
});
