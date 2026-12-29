import { expect, test } from "vitest";
import type { Status } from "@/api/types";
import { applyMove, dropOn, enterColumn, placeOf, type Move } from "./placement";

/** Builds a board from "id:status" words. */
const board = (words: string) => words.split(" ").map((word) => {
  const [id, status] = word.split(":");
  return { id, status: status as Status };
});

/** Lists the IDs in one column. */
const column = (tasks: { id: string; status: Status }[], status: Status) =>
  tasks.filter((task) => task.status === status).map(({ id }) => id).join("");

const tasks = board("a:todo b:todo c:todo x:done y:done");

test("drops a card up or down within its column", () => {
  expect(column(dropOn(tasks, "a", "c"), "todo")).toBe("bca");
  expect(column(dropOn(tasks, "c", "a"), "todo")).toBe("cab");
  expect(dropOn(tasks, "b", "b")).toBe(tasks);
});

test("names the neighbours after a drop", () => {
  expect(placeOf(dropOn(tasks, "a", "b"), "a")).toEqual({ taskId: "a", status: "todo", afterId: "b", beforeId: "c" });
  expect(placeOf(tasks, "a")).toEqual({ taskId: "a", status: "todo", afterId: undefined, beforeId: "b" });
  expect(placeOf(tasks, "gone")).toBeNull();
});

test("enters another column above, below or at the end", () => {
  expect(column(enterColumn(tasks, "a", "done", "x", false), "done")).toBe("axy");
  expect(column(enterColumn(tasks, "a", "done", "x", true), "done")).toBe("xay");
  expect(column(enterColumn(tasks, "a", "done", null, false), "done")).toBe("xya");
  expect(column(enterColumn(tasks, "a", "in_review", null, false), "in_review")).toBe("a");
});

test("keeps the order of several quick moves", () => {
  const moves: Move[] = [
    { taskId: "a", status: "done", beforeId: "x" },
    { taskId: "b", status: "done", afterId: "a" },
    { taskId: "a", status: "todo", afterId: "c" },
  ];
  const result = moves.reduce(applyMove, tasks);
  expect(column(result, "done")).toBe("bxy");
  expect(column(result, "todo")).toBe("ca");
});

test("a move next to a card that left the column goes to the end", () => {
  expect(column(applyMove(tasks, { taskId: "x", status: "todo", afterId: "y" }), "todo")).toBe("abcx");
});
