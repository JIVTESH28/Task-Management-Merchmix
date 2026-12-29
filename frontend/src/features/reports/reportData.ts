import type { Board, Priority, Progress } from "@/api/types";
import { PRIORITY_LABELS, STATUS_LABELS, STATUSES } from "@/components/ui";

export interface Bar { label: string; value: number }
export interface Day { date: string; created: number; completed: number }

const PRIORITIES: Priority[] = ["high", "medium", "low"];
const MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

/** Lists the task count of each status in workflow order. */
export const statusBars = (counts: Progress["by_status"]): Bar[] =>
  STATUSES.map((key) => ({ label: STATUS_LABELS[key], value: counts[key] ?? 0 }));

/** Lists the task count of each priority, highest first. */
export const priorityBars = (counts: Progress["by_priority"]): Bar[] =>
  PRIORITIES.map((key) => ({ label: PRIORITY_LABELS[key], value: counts[key] ?? 0 }));

/** Turns "2026-12-29" into "29 Dec" by reading the text, so the day never shifts. */
export function shortDate(date: string): string {
  const [, month, day] = date.split("-").map(Number);
  return `${day} ${MONTHS[month - 1]}`;
}

/** Adds up a list of days into total created and completed. */
export const sumDays = (days: Day[]) => days.reduce(
  (sum, day) => ({ created: sum.created + day.created, completed: sum.completed + day.completed }),
  { created: 0, completed: 0 },
);

/** Returns completed as a whole percent of total, rounded down so that 100 means everything is done. */
export const percent = (completed: number, total: number): number =>
  total ? Math.floor((completed / total) * 100) : 0;

/** Keeps the boards of one team, or all boards when no team is chosen. */
export const boardsOfTeam = (boards: Board[], teamId: string | null): Board[] =>
  teamId ? boards.filter((board) => board.team_id === teamId) : boards;
