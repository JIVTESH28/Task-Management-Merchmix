import type { Calendar } from "@/api/types";
import { formatMinutes } from "@/components/planning/duration";

/** Writes how many tasks were finished and how much time was logged on a day. Renders nothing on an empty day. */
export function DayTotals({ day, className }: { day?: Calendar["days"][number]; className?: string }) {
  if (!day || (day.completed === 0 && day.minutes === 0)) return null;
  const parts = [day.completed > 0 && `${day.completed} done`, day.minutes > 0 && formatMinutes(day.minutes)];
  return <span className={className}>{parts.filter(Boolean).join(" · ")}</span>;
}
