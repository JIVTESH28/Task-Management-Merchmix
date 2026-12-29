import { useState } from "react";
import { Outlet } from "react-router";
import { usePerformance } from "@/api/performance";
import { useSession } from "@/app/session";
import type { Span } from "@/components/planning/days";
import { PersonFilter, TeamFilter } from "@/components/planning/ScopeFilters";
import { localDay } from "@/components/tasks/dates";
import { Dimmed, ErrorState, PageHeader, Skeleton } from "@/components/ui";
import { AccomplishmentsCard } from "./AccomplishmentsCard";
import { BurndownCard } from "./BurndownCard";
import { lastDays } from "./period";
import { PeriodPicker } from "./PeriodPicker";
import styles from "./reports.module.css";
import { ResultsCard } from "./ResultsCard";

interface ResultsProps { period: Span; teamId: string | null; isAdmin: boolean }

/** Loads and shows the results per team and per person. */
function Results({ period, teamId, isAdmin }: ResultsProps) {
  const { data, error, isPlaceholderData, refetch } = usePerformance({ ...period, teamId });
  if (error && !data) return <ErrorState error={error} onRetry={() => void refetch()} />;
  if (!data) return <Skeleton variant="chart" label="Loading results" />;
  return (
    <Dimmed when={isPlaceholderData}>
      <div className={styles.results}>
        <ResultsCard title={isAdmin ? "Teams" : "Your work per team"} first="Team"
          rows={data.teams.map((team) => ({ name: team.members === null ? team.name : `${team.name} (${team.members})`, results: team }))} />
        <ResultsCard title={isAdmin ? "People" : "You"} first="Person" rows={data.people.map((person) => ({ name: person.full_name, results: person }))} />
      </div>
    </Dimmed>
  );
}

/** The Performance page: results per team and person, the burndown and the finished work of a period. */
export default function PerformancePage() {
  const today = localDay(new Date());
  const [period, setPeriod] = useState(() => lastDays(30, today));
  const [teamId, setTeamId] = useState<string | null>(null);
  const [person, setPerson] = useState<string | null>(null);
  const isAdmin = useSession().user?.role === "admin";
  const scope = { ...period, teamId, person };
  return (
    <>
      <PageHeader title="Performance" subtitle={isAdmin ? "What each team and person got done." : "What you got done."} />
      <div className={styles.filters}>
        <PeriodPicker period={period} today={today} onChange={setPeriod} />
        <TeamFilter value={teamId} onChange={setTeamId} />
      </div>
      <Results period={period} teamId={teamId} isAdmin={isAdmin} />
      {isAdmin && <div className={styles.filters}><PersonFilter value={person} onChange={setPerson} /></div>}
      <BurndownCard scope={scope} />
      <AccomplishmentsCard key={JSON.stringify(scope)} scope={scope} />
      <Outlet />
    </>
  );
}
