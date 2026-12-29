import type { Calendar } from "@/api/types";
import { eachDay, longDay, monthSpan } from "@/components/planning/days";
import { formatDay } from "@/components/tasks/dates";
import { Card, EmptyState } from "@/components/ui";
import styles from "./calendar.module.css";
import { DayTotals } from "./DayTotals";
import { agendaOn, type Placed } from "./layout";
import { TaskBar } from "./TaskBar";

interface AgendaProps { month: string; today: string; placed: Placed[]; totals: Map<string, Calendar["days"][number]> }

/** The month as a list by day, for narrow screens. Days with nothing on them are left out. */
export function Agenda({ month, today, placed, totals }: AgendaProps) {
  const days = eachDay(monthSpan(month))
    .map((day) => ({ day, tasks: agendaOn(placed, day), total: totals.get(day) }))
    .filter(({ tasks, total }) => tasks.length > 0 || total);
  if (days.length === 0) return <EmptyState title="Nothing this month" text="Tasks with a date in this month show here." />;
  return (
    <Card>
      <ul className={styles.agenda}>
        {days.map(({ day, tasks, total }) => (
          <li key={day}>
            <h3 aria-current={day === today ? "date" : undefined}>{longDay(day)}{day === today && " (today)"}</h3>
            <DayTotals day={total} className={styles.mute} />
            {tasks.map((task) => (
              <TaskBar key={task.id} task={task} today={today}>
                {task.due_date && <small>due {formatDay(task.due_date)}</small>}
              </TaskBar>
            ))}
          </li>
        ))}
      </ul>
    </Card>
  );
}
