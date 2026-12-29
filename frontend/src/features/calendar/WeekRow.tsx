import { longDay } from "@/components/planning/days";
import type { Calendar } from "@/api/types";
import styles from "./calendar.module.css";
import { DayTotals } from "./DayTotals";
import { hiddenOn, VISIBLE_LANES, weekBars, type Placed } from "./layout";
import { TaskBar } from "./TaskBar";

interface WeekRowProps {
  week: string[]; month: string; today: string; placed: Placed[];
  totals: Map<string, Calendar["days"][number]>; onOpenDay: (day: string) => void;
}

/** One week of the month grid: a cell per day with the task bars drawn across the cells. */
export function WeekRow({ week, month, today, placed, totals, onOpenDay }: WeekRowProps) {
  const bars = weekBars(placed, week);
  return (
    <div className={styles.week}>
      {week.map((day, column) => {
        const hidden = hiddenOn(bars, column);
        const place = { gridColumn: column + 1 };
        return (
          <div key={day} className={styles.day} data-outside={!day.startsWith(month) || undefined}>
            <i className={styles.cell} style={place} />
            <button
              type="button" className={styles.date} style={place} aria-current={day === today ? "date" : undefined}
              aria-label={`Open ${longDay(day)}`} onClick={() => onOpenDay(day)}
            >
              <span>{Number(day.slice(8))}</span>
            </button>
            {hidden > 0 && (
              <button type="button" className={styles.more} style={place} aria-label={`${hidden} more on ${longDay(day)}`} onClick={() => onOpenDay(day)}>
                +{hidden} more
              </button>
            )}
            <div className={styles.totals} style={place}><DayTotals day={totals.get(day)} /></div>
          </div>
        );
      })}
      {bars.filter(({ lane }) => lane < VISIBLE_LANES).map(({ task, start, end, lane, cutLeft, cutRight }) => (
        <TaskBar key={task.id} task={task} today={today} cutLeft={cutLeft} cutRight={cutRight}
          style={{ gridColumn: `${start + 1} / ${end + 2}`, gridRow: lane + 2 }} />
      ))}
    </div>
  );
}
