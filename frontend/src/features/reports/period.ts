import { addDays, daysBetween, type Span } from "@/components/planning/days";

const MAX_DAYS = 366;

/** Returns the last `days` days up to and including `today`. */
export const lastDays = (days: number, today: string): Span => ({ from: addDays(today, 1 - days), to: today });

/** Says what is wrong with a chosen period, or returns null when it can be sent. */
export function periodError({ from, to }: Span): string | null {
  if (!from || !to) return "Choose both dates.";
  if (to < from) return "The last day cannot be before the first day.";
  return daysBetween(from, to) >= MAX_DAYS ? `Choose at most ${MAX_DAYS} days.` : null;
}
