import type { Task } from "@/api/types";

const DAY_MS = 86_400_000;
const WEEKDAY_OF_DAY_ZERO = 3;
const MONTHS = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];

export interface Span { from: string; to: string }

/** Counts the days from 1970-01-01 to a YYYY-MM-DD day. */
function dayNumber(day: string): number {
  const [year, month, date] = day.split("-").map(Number);
  return Date.UTC(year, month - 1, date) / DAY_MS;
}

/** Moves a day forward, or back with a negative count. */
export const addDays = (day: string, count: number): string =>
  new Date((dayNumber(day) + count) * DAY_MS).toISOString().slice(0, 10);

/** Counts the days from one day to another. The same day gives 0. */
export const daysBetween = (from: string, to: string): number => dayNumber(to) - dayNumber(from);

/** Lists every day of a span, both ends included. */
export const eachDay = ({ from, to }: Span): string[] =>
  Array.from({ length: daysBetween(from, to) + 1 }, (_, index) => addDays(from, index));

/** Returns the weekday of a day, counted from Monday as 0. */
export const weekday = (day: string): number => (((dayNumber(day) + WEEKDAY_OF_DAY_ZERO) % 7) + 7) % 7;

/** Moves a YYYY-MM month forward, or back with a negative count. */
export function addMonths(month: string, count: number): string {
  const [year, number] = month.split("-").map(Number);
  const total = year * 12 + number - 1 + count;
  return `${String(Math.floor(total / 12)).padStart(4, "0")}-${String((total % 12) + 1).padStart(2, "0")}`;
}

/** Returns the first and last day of a run of months that starts with a YYYY-MM month. */
export const monthSpan = (month: string, months = 1): Span =>
  ({ from: `${month}-01`, to: addDays(`${addMonths(month, months)}-01`, -1) });

/** Splits the full weeks that cover a month into rows of seven days, Monday first. */
export function monthWeeks(month: string): string[][] {
  const { from, to } = monthSpan(month);
  const days = eachDay({ from: addDays(from, -weekday(from)), to: addDays(to, 6 - weekday(to)) });
  return Array.from({ length: days.length / 7 }, (_, week) => days.slice(week * 7, week * 7 + 7));
}

/** Names a YYYY-MM month, such as "February 2028". */
export const monthLabel = (month: string): string => `${MONTHS[Number(month.slice(5)) - 1]} ${month.slice(0, 4)}`;

/** Names a day in full, such as "29 December 2026". */
export const longDay = (day: string): string => `${Number(day.slice(8))} ${monthLabel(day.slice(0, 7))}`;

/** Says whether two spans share at least one day. */
export const overlaps = (a: Span, b: Span): boolean => a.from <= b.to && a.to >= b.from;

/**
 * Finds the days a task takes up in a view: its start to due dates, or its one date.
 * A finished task without dates in the view sits on the UTC day it was finished. Null means it is not in the view.
 */
export function placeTask({ start_date, due_date, completed_at }: Pick<Task, "start_date" | "due_date" | "completed_at">, view: Span): Span | null {
  const from = start_date ?? due_date;
  const planned = from && { from, to: due_date ?? from };
  if (planned && overlaps(planned, view)) return planned;
  const finished = completed_at?.slice(0, 10);
  const done = finished && { from: finished, to: finished };
  return done && overlaps(done, view) ? done : null;
}

/** Says whether an unfinished task was due before today. */
export const isOverdue = ({ due_date, completed_at }: Pick<Task, "due_date" | "completed_at">, today: string): boolean =>
  !completed_at && due_date !== null && due_date < today;
