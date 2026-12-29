import type { Task } from "@/api/types";

const SOON_DAYS = 7;

/** Formats a Date as YYYY-MM-DD in the reader's own time zone. */
export function localDay(date: Date): string {
  const pad = (part: number) => String(part).padStart(2, "0");
  return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}`;
}

/** Says whether an open task is overdue, or due today or within 7 days. Null when neither applies. */
export function dueMark({ due_date, status }: Pick<Task, "due_date" | "status">, now = new Date()): "overdue" | "soon" | null {
  if (!due_date || status === "done") return null;
  if (due_date < localDay(now)) return "overdue";
  const limit = new Date(now.getFullYear(), now.getMonth(), now.getDate() + SOON_DAYS);
  return due_date <= localDay(limit) ? "soon" : null;
}

/** Turns YYYY-MM-DD into a short date such as "29 Dec". The year shows only when it is not this year. */
export function formatDay(day: string, now = new Date()): string {
  const [year, month, date] = day.split("-").map(Number);
  return new Date(year, month - 1, date).toLocaleDateString("en-GB", {
    day: "numeric", month: "short", ...(year !== now.getFullYear() && { year: "numeric" }),
  });
}

/** Returns a message when the due date is before the start date, otherwise null. */
export const dateOrderError = (start: string | null, due: string | null) =>
  start && due && due < start ? "The due date cannot be before the start date." : null;
