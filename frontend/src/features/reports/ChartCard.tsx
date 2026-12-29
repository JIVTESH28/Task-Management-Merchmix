import { useId, type ReactNode } from "react";
import { Card } from "@/components/ui";
import { DataTable } from "./DataTable";
import styles from "./reports.module.css";

interface ChartCardProps {
  title: string; summary: string; head: string[]; rows: (string | number)[][]; wide?: boolean; children: ReactNode;
}

/** Frames a chart with a title, a one-line summary and the same numbers as a table. */
export function ChartCard({ title, summary, head, rows, wide = false, children }: ChartCardProps) {
  const titleId = useId();
  return (
    <section className={wide ? styles.wide : undefined} aria-labelledby={titleId}>
      <Card className={styles.stretch}>
        <div className={styles.card}>
          <header>
            <h2 id={titleId}>{title}</h2>
            <p className={styles.muted}>{summary}</p>
          </header>
          {children}
          <details className={styles.details}>
            <summary>Show as table</summary>
            <div className={styles.tableScroll}><DataTable caption={title} head={head} rows={rows} /></div>
          </details>
        </div>
      </Card>
    </section>
  );
}
