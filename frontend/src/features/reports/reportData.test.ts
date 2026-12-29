import { describe, expect, it } from "vitest";
import { progressQuery } from "@/api/reports";
import { boardsOfTeam, percent, priorityBars, shortDate, statusBars, sumDays } from "./reportData";

describe("report data", () => {
  it("orders statuses by workflow", () => {
    expect(statusBars({ done: 4, todo: 1, in_review: 3, in_progress: 2 }).map((bar) => bar.value)).toEqual([1, 2, 3, 4]);
  });
  it("orders priorities from high to low", () => {
    expect(priorityBars({ low: 1, medium: 2, high: 3 })).toEqual([
      { label: "High", value: 3 }, { label: "Medium", value: 2 }, { label: "Low", value: 1 },
    ]);
  });
  it("shows dates without shifting the day", () => {
    expect(shortDate("2026-12-29")).toBe("29 Dec");
    expect(shortDate("2026-01-01")).toBe("1 Jan");
  });
  it("adds up days and handles none", () => {
    expect(sumDays([])).toEqual({ created: 0, completed: 0 });
    expect(sumDays([
      { date: "2026-12-28", created: 2, completed: 1 }, { date: "2026-12-29", created: 3, completed: 0 },
    ])).toEqual({ created: 5, completed: 1 });
  });
  it("rounds percentages down and avoids dividing by zero", () => {
    expect(percent(1, 3)).toBe(33);
    expect(percent(199, 200)).toBe(99);
    expect(percent(0, 0)).toBe(0);
  });
  it("filters boards by team", () => {
    const boards = [
      { id: "b1", team_id: "t1", team_name: "One", name: "A" }, { id: "b2", team_id: "t2", team_name: "Two", name: "B" },
    ];
    expect(boardsOfTeam(boards, "t2").map((board) => board.id)).toEqual(["b2"]);
    expect(boardsOfTeam(boards, null)).toHaveLength(2);
  });
  it("sends only the chosen filters", () => {
    expect(progressQuery({ teamId: null, boardId: null })).toBe("");
    expect(progressQuery({ teamId: "t1", boardId: "b1" })).toBe("?team_id=t1&board_id=b1");
  });
});
