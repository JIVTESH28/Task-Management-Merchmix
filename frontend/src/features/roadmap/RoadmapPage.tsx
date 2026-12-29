import { useState } from "react";
import { Outlet } from "react-router";
import { useBoards } from "@/api/boards";
import { useCalendar } from "@/api/calendar";
import { monthLabel } from "@/components/planning/days";
import { MonthNav } from "@/components/planning/MonthNav";
import { ScopeFilters } from "@/components/planning/ScopeFilters";
import { usePlanView } from "@/components/planning/usePlanView";
import { Dimmed, Dropdown, EmptyState, ErrorState, Field, PageHeader, Skeleton } from "@/components/ui";
import styles from "./roadmap.module.css";
import { groupRows, MONTHS_SHOWN, timelineSpan, type Scale } from "./timeline";
import { TimelineChart } from "./TimelineChart";
import { UndatedTasks } from "./UndatedTasks";

const SCALES: { value: Scale; label: string }[] = [{ value: "month", label: "Month" }, { value: "quarter", label: "Quarter" }];

/** The Roadmap page: tasks as bars over a month or a quarter, grouped by board. */
export default function RoadmapPage() {
  const { month, today, scope, params, change, setMonth, setScope } = usePlanView();
  const [jumps, setJumps] = useState(0);
  const scale: Scale = params.get("scale") === "month" ? "month" : "quarter";
  const view = timelineSpan(month, scale);
  const first = view.from.slice(0, 7);
  const { data, error, isPlaceholderData, refetch } = useCalendar(view, scope);
  const { data: boards = [] } = useBoards();
  const groups = groupRows(data?.tasks ?? [], boards, view);
  const boardIds = boards
    .filter(({ id, team_id }) => (!scope.boardId || id === scope.boardId) && (!scope.teamId || team_id === scope.teamId))
    .map(({ id }) => id);

  /** Shows another month. Null is Today, which also scrolls the timeline back to today's line. */
  const show = (next: string | null) => {
    setMonth(next);
    if (next === null) setJumps(jumps + 1);
  };

  return (
    <>
      <PageHeader title="Roadmap" subtitle="When work starts and when it is due." />
      <ScopeFilters scope={scope} onChange={setScope} withPerson>
        <Field label="Scale"><Dropdown label="Scale" value={scale} options={SCALES} onChange={(value) => change({ scale: value })} /></Field>
      </ScopeFilters>
      <MonthNav label={scale === "month" ? monthLabel(first) : `${monthLabel(first)} to ${monthLabel(view.to.slice(0, 7))}`}
        month={first} step={MONTHS_SHOWN[scale]} onChange={show} />
      {error && !data && <ErrorState error={error} onRetry={() => void refetch()} />}
      {!error && !data && <Skeleton variant="chart" label="Loading roadmap" />}
      {data && (
        <Dimmed when={isPlaceholderData}>
          {data.truncated && <p role="status" className={styles.note}>Only the first {data.tasks.length} tasks are shown. Use a filter to see the rest.</p>}
          {groups.length > 0
            ? <TimelineChart key={jumps} groups={groups} view={view} scale={scale} today={today} />
            : <EmptyState title="Nothing planned here" text="Tasks with a start or due date in this period show here." />}
        </Dimmed>
      )}
      <UndatedTasks boardIds={boardIds} person={scope.person} />
      <Outlet />
    </>
  );
}
