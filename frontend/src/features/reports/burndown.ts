import type { Burndown } from "@/api/types";
import { shortDate } from "./reportData";

export interface BurndownPoint { label: string; remaining: number; ideal: number }

/** Adds the ideal pace to each day: a straight line from the first day's open tasks to zero on the last day. */
export function burndownPoints(days: Burndown["days"]): BurndownPoint[] {
  const first = days[0]?.remaining ?? 0;
  const steps = Math.max(days.length - 1, 1);
  return days.map(({ date, remaining }, index) => ({
    label: shortDate(date), remaining, ideal: Math.round(first * (1 - index / steps) * 10) / 10,
  }));
}
