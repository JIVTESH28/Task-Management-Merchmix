import type { Board, Task } from "@/api/types";
import { addMonths, daysBetween, eachDay, monthSpan, overlaps, placeTask, weekday, type Span } from "@/components/planning/days";

export type Scale = "month" | "quarter";
export const MONTHS_SHOWN: Record<Scale, number> = { month: 1, quarter: 3 };

export interface Position { offset: number; length: number; cutLeft: boolean; cutRight: boolean }
export interface Row { task: Task; span: Span; isSubtask: boolean }
export interface Group { board: Pick<Board, "id" | "name" | "team_name">; rows: Row[] }

/** Returns the days shown for a month: that month, or the calendar quarter around it. */
export function timelineSpan(month: string, scale: Scale): Span {
  if (scale === "month") return monthSpan(month);
  return monthSpan(addMonths(month, -((Number(month.slice(5)) - 1) % 3)), 3);
}

/** Finds where a span sits in a view, in days from its left edge. Null when it is outside. */
export function position(span: Span, view: Span): Position | null {
  if (!overlaps(span, view)) return null;
  const from = span.from > view.from ? span.from : view.from;
  const to = span.to < view.to ? span.to : view.to;
  return { offset: daysBetween(view.from, from), length: daysBetween(from, to) + 1, cutLeft: span.from < view.from, cutRight: span.to > view.to };
}

/** Lists the labelled days of the header: every day of a month, or the Mondays of a quarter. */
export const ticks = (view: Span, scale: Scale): string[] =>
  eachDay(view).filter((day) => scale === "month" || weekday(day) === 0);

/** Lists the YYYY-MM months of a view with their number of days. */
export function monthsIn(view: Span): { month: string; days: number }[] {
  const count = new Map<string, number>();
  for (const day of eachDay(view)) count.set(day.slice(0, 7), (count.get(day.slice(0, 7)) ?? 0) + 1);
  return [...count].map(([month, days]) => ({ month, days }));
}

/** Collects rows into lists by a key, keeping their order. */
function listsBy(rows: Row[], keyOf: (row: Row) => string | null): Map<string | null, Row[]> {
  const lists = new Map<string | null, Row[]>();
  for (const row of rows) {
    const list = lists.get(keyOf(row));
    if (list) list.push(row);
    else lists.set(keyOf(row), [row]);
  }
  return lists;
}

/** Groups tasks by board, by start day, with each subtask under its parent. Tasks outside the view are dropped. */
export function groupRows(tasks: Task[], boards: Board[], view: Span): Group[] {
  const rows = tasks
    .flatMap((task) => {
      const span = placeTask(task, view);
      return span ? [{ task, span, isSubtask: task.parent_id !== null }] : [];
    })
    .sort((a, b) => a.span.from.localeCompare(b.span.from) || a.task.title.localeCompare(b.task.title));
  const shown = new Set(rows.map(({ task }) => task.id));
  const children = listsBy(rows, ({ task }) => task.parent_id);
  const parents = listsBy(rows.filter(({ task }) => !task.parent_id || !shown.has(task.parent_id)), ({ task }) => task.board_id);
  return [...parents].map(([id, top]) => ({
    board: boards.find((board) => board.id === id) ?? { id: id ?? "", name: "Other board", team_name: "" },
    rows: top.flatMap((row) => [row, ...(children.get(row.task.id) ?? [])]),
  })).sort((a, b) => a.board.name.localeCompare(b.board.name));
}
