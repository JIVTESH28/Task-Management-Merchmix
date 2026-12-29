import { useEffect, useRef, type CSSProperties } from "react";
import type { Task } from "@/api/types";
import { daysBetween, isOverdue, longDay, monthLabel, type Span } from "@/components/planning/days";
import { TaskLink } from "@/components/planning/TaskLink";
import { Card } from "@/components/ui";
import styles from "./roadmap.module.css";
import { monthsIn, position, ticks, type Group, type Row, type Scale } from "./timeline";

const DAY_WIDTH: Record<Scale, number> = { month: 34, quarter: 13 };
const DAYS_BEFORE_TODAY = 7;

interface TimelineProps { groups: Group[]; view: Span; scale: Scale; today: string }

/** Tasks as bars from start to due date, grouped by board. It scrolls inside its own box and opens near today. */
export function TimelineChart({ groups, view, scale, today }: TimelineProps) {
  const width = DAY_WIDTH[scale];
  const days = daysBetween(view.from, view.to) + 1;
  const now = position({ from: today, to: today }, view);
  const box = useRef<HTMLDivElement>(null);
  const start = now ? Math.max(now.offset - DAYS_BEFORE_TODAY, 0) * width : 0;
  useEffect(() => { box.current!.scrollLeft = start; }, [start, view.from]);
  const size = { "--day": `${width}px`, "--days": days } as CSSProperties;
  return (
    <Card>
      <div ref={box} className={styles.scroll} role="region" aria-label="Timeline" tabIndex={0}>
        <div className={styles.timeline} style={size}>
          <div className={styles.header} aria-hidden="true">
            <span className={styles.name} />
            <div className={styles.track}>
              {monthsIn(view).map(({ month, days: length }) => <strong key={month} style={{ width: length * width }}>{monthLabel(month)}</strong>)}
              {ticks(view, scale).map((day) => (
                <span key={day} className={styles.tick} style={{ left: daysBetween(view.from, day) * width }}>{Number(day.slice(8))}</span>
              ))}
            </div>
          </div>
          {groups.map(({ board, rows }) => (
            <section key={board.id} aria-label={board.name}>
              <h2 className={styles.board}><span>{board.name}{board.team_name && <small>{board.team_name}</small>}</span></h2>
              <ul>{rows.map((row) => <TimelineRow key={row.task.id} row={row} view={view} today={today} />)}</ul>
            </section>
          ))}
          {now && <i className={styles.today} style={{ "--offset": now.offset } as CSSProperties} title="Today" />}
        </div>
      </div>
    </Card>
  );
}

/** Describes a task's dates and state in words. */
function describe({ completed_at, due_date }: Task, { from, to }: Span, overdue: boolean): string {
  const dates = from === to ? longDay(from) : `${longDay(from)} to ${longDay(to)}`;
  return `${dates}${completed_at ? ", finished" : overdue ? ", overdue" : due_date ? "" : ", no due date"}`;
}

/** One task: its name on the left and its bar on the track. */
function TimelineRow({ row: { task, span, isSubtask }, view, today }: { row: Row; view: Span; today: string }) {
  const place = position(span, view);
  const overdue = isOverdue(task, today);
  const state = task.completed_at ? "finished" : overdue ? "overdue" : "open";
  const description = describe(task, span, overdue);
  return (
    <li className={styles.row}>
      <TaskLink taskId={task.id} className={styles.name} data-subtask={isSubtask || undefined} aria-label={`${task.title}, ${description}`} title={task.title}>
        <span>{task.title}</span>
      </TaskLink>
      <div className={styles.track}>
        {place && (
          <TaskLink
            taskId={task.id} className={styles.bar} tabIndex={-1} aria-hidden="true" title={`${task.title}: ${description}`}
            data-priority={task.priority} data-state={state} data-cut-left={place.cutLeft || undefined} data-cut-right={place.cutRight || undefined}
            style={{ "--offset": place.offset, "--length": place.length } as CSSProperties}
          >
            {overdue && "!"}
          </TaskLink>
        )}
      </div>
    </li>
  );
}
