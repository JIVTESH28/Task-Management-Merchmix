const HOUR_MS = 3_600_000;
const MAX_TIMER_MS = 12 * HOUR_MS;
const MAX_MINUTES = 1440;

/** Writes minutes as hours and minutes, such as "2h 05m" or "45m". */
export function formatMinutes(minutes: number): string {
  const hours = Math.floor(minutes / 60);
  return hours ? `${hours}h ${String(minutes % 60).padStart(2, "0")}m` : `${minutes}m`;
}

/** Writes the time since a timestamp as "1:05:09". It stays between zero and the 12 hours a timer may run. */
export function formatClock(startedAt: string, now: number): string {
  const seconds = Math.floor(Math.min(Math.max(now - Date.parse(startedAt), 0), MAX_TIMER_MS) / 1000);
  const pad = (part: number) => String(part).padStart(2, "0");
  return `${Math.floor(seconds / 3600)}:${pad(Math.floor(seconds / 60) % 60)}:${pad(seconds % 60)}`;
}

/** Turns typed hours and minutes into whole minutes. Null when they are not numbers or not between 1 minute and 24 hours. */
export function parseDuration(hours: string, minutes: string): number | null {
  const parts = [hours, minutes].map((part) => part.trim() || "0");
  if (!parts.every((part) => /^\d{1,4}$/.test(part))) return null;
  const total = Number(parts[0]) * 60 + Number(parts[1]);
  return total >= 1 && total <= MAX_MINUTES ? total : null;
}
