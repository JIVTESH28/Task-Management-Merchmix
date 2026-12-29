import { expect, test } from "vitest";
import type { EventKind } from "@/api/types";
import { describeEvent } from "./sentence";

const NAMES: Record<string, string> = { todo: "To do", in_test: "In test" };
const statusName = (key: string) => NAMES[key] ?? key;

test.each([
  ["created", null, null, "Bond created this task"],
  ["status", "todo", "in_test", "Bond moved this from To do to In test"],
  ["priority", "low", "high", "Bond changed the priority from Low to High"],
  ["assignee", null, "Eve", "Bond assigned this to Eve"],
  ["assignee", "Eve", "Q", "Bond reassigned this from Eve to Q"],
  ["assignee", "Eve", null, "Bond removed Eve from this"],
  ["dates", null, "2020-12-01 / 2020-12-05", "Bond set the dates to 1 Dec 2020 / 5 Dec 2020"],
  ["dates", "2020-12-01 / 2020-12-05", null, "Bond cleared the dates"],
  ["details", null, null, "Bond edited the details"],
] as [EventKind, string | null, string | null, string][])("describes %s from %s to %s", (kind, from, to, text) => {
  expect(describeEvent({ kind, from, to, actor_name: "Bond" }, statusName)).toBe(text);
});

test("copes with a deleted person", () => {
  expect(describeEvent({ kind: "created", from: null, to: null, actor_name: null }, statusName)).toBe("Someone who has left created this task");
});
