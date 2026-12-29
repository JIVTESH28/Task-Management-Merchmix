import type { Priority, TaskEvent } from "@/api/types";
import { formatDay } from "@/components/tasks/dates";
import { PRIORITY_LABELS } from "@/components/ui";

type Change = Pick<TaskEvent, "kind" | "from" | "to" | "actor_name">;

/** Rewrites every YYYY-MM-DD in a text as a short date. */
const readableDates = (text: string) => text.replace(/\d{4}-\d{2}-\d{2}/g, (day) => formatDay(day));

/** Describes one change to a task in a sentence. `statusName` turns a status key into its name. */
export function describeEvent({ kind, from, to, actor_name }: Change, statusName: (key: string) => string): string {
  const who = actor_name ?? "Someone who has left";
  const priority = (key: string | null) => PRIORITY_LABELS[key as Priority] ?? key;
  switch (kind) {
    case "created": return `${who} created this task`;
    case "status": return `${who} moved this from ${statusName(from ?? "")} to ${statusName(to ?? "")}`;
    case "priority": return `${who} changed the priority from ${priority(from)} to ${priority(to)}`;
    case "assignee":
      if (!to) return `${who} removed ${from ?? "the person"} from this`;
      return from ? `${who} reassigned this from ${from} to ${to}` : `${who} assigned this to ${to}`;
    case "dates":
      if (!to) return `${who} cleared the dates`;
      return `${who} set the dates to ${readableDates(to)}${from ? `, from ${readableDates(from)}` : ""}`;
    case "details": return `${who} edited the details`;
  }
}
