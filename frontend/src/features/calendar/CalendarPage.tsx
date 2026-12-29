import { useMemo, useState } from "react";
import { Outlet } from "react-router";
import { useCalendar } from "@/api/calendar";
import type { Calendar } from "@/api/types";
import { monthLabel, monthWeeks } from "@/components/planning/days";
import { MonthNav } from "@/components/planning/MonthNav";
import { ScopeFilters } from "@/components/planning/ScopeFilters";
import { usePlanView } from "@/components/planning/usePlanView";
import { Card, Dimmed, ErrorState, PageHeader, Skeleton } from "@/components/ui";
import { Agenda } from "./Agenda";
import styles from "./calendar.module.css";
import { DayDialog } from "./DayDialog";
import { placeTasks, tasksOn } from "./layout";
import { WeekRow } from "./WeekRow";

const WEEKDAYS = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

/** Shows a month as a grid, or as a list by day on narrow screens. */
function Month({ calendar, month, today }: { calendar: Calendar; month: string; today: string }) {
  const [openDay, setOpenDay] = useState<string | null>(null);
  const weeks = useMemo(() => monthWeeks(month), [month]);
  const placed = useMemo(() => placeTasks(calendar.tasks, { from: weeks[0][0], to: weeks[weeks.length - 1][6] }), [calendar.tasks, weeks]);
  const totals = useMemo(() => new Map(calendar.days.map((day) => [day.date, day])), [calendar.days]);
  return (
    <>
      {calendar.truncated && <p role="status" className={styles.mute}>Only the first {calendar.tasks.length} tasks are shown. Use a filter to see the rest.</p>}
      <div className={styles.grid}>
        <Card className={styles.month}>
          <div className={styles.weekdays}>{WEEKDAYS.map((name) => <span key={name}>{name}</span>)}</div>
          {weeks.map((week) => (
            <WeekRow key={week[0]} week={week} month={month} today={today} placed={placed} totals={totals} onOpenDay={setOpenDay} />
          ))}
        </Card>
      </div>
      <div className={styles.list}><Agenda month={month} today={today} placed={placed} totals={totals} /></div>
      {openDay && (
        <DayDialog day={openDay} today={today} tasks={tasksOn(placed, openDay)} total={totals.get(openDay)} onClose={() => setOpenDay(null)} />
      )}
    </>
  );
}

/** The Calendar page: tasks on their days, with finished work and logged time per day. */
export default function CalendarPage() {
  const { month, today, scope, setMonth, setScope } = usePlanView();
  const weeks = monthWeeks(month);
  const { data, error, isPlaceholderData, refetch } = useCalendar({ from: weeks[0][0], to: weeks[weeks.length - 1][6] }, scope);
  return (
    <>
      <PageHeader title="Calendar" subtitle="What is planned, and what was finished." />
      <ScopeFilters scope={scope} onChange={setScope} withPerson />
      <MonthNav label={monthLabel(month)} month={month} onChange={setMonth} />
      {error && !data && <ErrorState error={error} onRetry={() => void refetch()} />}
      {!error && !data && <Skeleton variant="table" label="Loading calendar" />}
      {data && <Dimmed when={isPlaceholderData}><Month calendar={data} month={month} today={today} /></Dimmed>}
      <Outlet />
    </>
  );
}
