import type { Task } from "@/api/types";
import { daysBetween, monthSpan, overlaps, placeTask, type Span } from "@/components/planning/days";

export const VISIBLE_LANES = 3;

export interface Placed { task: Task; span: Span }
/** A task's part of one week: columns 0 to 6, its row, and whether it goes on outside the week. */
export interface Bar extends Placed { start: number; end: number; lane: number; cutLeft: boolean; cutRight: boolean }

/** Gives each task its days in the view, earliest first and longer ones before shorter. Drops tasks outside it. */
export const placeTasks = (tasks: Task[], view: Span): Placed[] =>
  tasks
    .flatMap((task) => {
      const span = placeTask(task, view);
      return span ? [{ task, span }] : [];
    })
    .sort((a, b) => a.span.from.localeCompare(b.span.from) || b.span.to.localeCompare(a.span.to) || a.task.title.localeCompare(b.task.title));

/** Cuts placed tasks to one week and gives each the first free row, so bars never overlap. */
export function weekBars(placed: Placed[], week: string[]): Bar[] {
  const view = { from: week[0], to: week[6] };
  const lastDayOfLane: number[] = [];
  return placed.filter(({ span }) => overlaps(span, view)).map(({ task, span }) => {
    const start = Math.max(daysBetween(view.from, span.from), 0);
    const end = Math.min(daysBetween(view.from, span.to), 6);
    const free = lastDayOfLane.findIndex((last) => last < start);
    const lane = free < 0 ? lastDayOfLane.length : free;
    lastDayOfLane[lane] = end;
    return { task, span, start, end, lane, cutLeft: span.from < view.from, cutRight: span.to > view.to };
  });
}

/** Counts the bars of a week that have no visible row on one weekday column. */
export const hiddenOn = (bars: Bar[], column: number): number =>
  bars.filter(({ lane, start, end }) => lane >= VISIBLE_LANES && start <= column && end >= column).length;

/** Lists the placed tasks that take up a day. */
export const tasksOn = (placed: Placed[], day: string): Task[] =>
  placed.filter(({ span }) => overlaps(span, { from: day, to: day })).map(({ task }) => task);

/** Lists the tasks for a day in the list view: a long task shows on its first and last day of the month only. */
export function agendaOn(placed: Placed[], day: string): Task[] {
  const month = monthSpan(day.slice(0, 7));
  return placed
    .filter(({ span }) => day === (span.from > month.from ? span.from : month.from) || day === (span.to < month.to ? span.to : month.to))
    .map(({ task }) => task);
}
