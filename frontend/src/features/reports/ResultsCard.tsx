import type { PersonResults, TeamResults } from "@/api/types";
import { formatMinutes } from "@/components/planning/duration";
import { Card } from "@/components/ui";
import { BarsChart } from "./BarsChart";
import { DataTable } from "./DataTable";
import styles from "./reports.module.css";

const HEAD = ["Assigned", "Finished", "On time", "Late", "Overdue", "Time logged"];
const CHART_ROWS = 10;

/** One line of results with the name to show for it. */
export interface NamedResults { name: string; results: TeamResults | PersonResults }

/** A table of results per team or person, with a chart of the ones that finished most. */
export function ResultsCard({ title, first, rows }: { title: string; first: string; rows: NamedResults[] }) {
  const cells = rows.map(({ name, results: r }) => [name, r.assigned, r.completed, r.on_time, r.late, r.overdue, formatMinutes(r.minutes)]);
  const bars = rows
    .map(({ name, results }) => ({ label: name, value: results.completed }))
    .sort((a, b) => b.value - a.value)
    .slice(0, CHART_ROWS);
  return (
    <section aria-label={title}>
      <Card>
        <div className={styles.card}>
          <header><h2>{title}</h2><p className={styles.muted}>Assigned and overdue are as of now. The rest counts this period.</p></header>
          {rows.length === 0 ? <p className={styles.chartEmpty}>Nothing to show yet.</p> : (
            <>
              <div className={styles.wideTable} role="region" aria-label={`${title}, table`} tabIndex={0}><DataTable caption={title} head={[first, ...HEAD]} rows={cells} /></div>
              <div>
                <h3>Tasks finished{rows.length > CHART_ROWS && `, top ${CHART_ROWS}`}</h3>
                <BarsChart name={`${title}, tasks finished`} bars={bars} labelWidth={130} />
              </div>
            </>
          )}
        </div>
      </Card>
    </section>
  );
}
