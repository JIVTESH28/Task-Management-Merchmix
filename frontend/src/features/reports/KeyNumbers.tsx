import type { Progress } from "@/api/types";
import { Card } from "@/components/ui";
import styles from "./reports.module.css";

/** Shows the four headline numbers: completion, open, overdue and due soon. */
export function KeyNumbers({ progress }: { progress: Progress }) {
  const { total, completed, completion_percent, overdue, due_soon } = progress;
  const items = [
    { label: "Completed", value: `${completion_percent}%`, note: `${completed} of ${total} tasks` },
    { label: "Open", value: total - completed, note: "Not done yet" },
    { label: "Overdue", value: overdue, note: "Open, past the due date" },
    { label: "Due in 7 days", value: due_soon, note: "Open, including today" },
  ];
  return (
    <section className={styles.keyNumbers} aria-label="Key numbers">
      {items.map(({ label, value, note }) => (
        <Card key={label}>
          <dl className={styles.keyNumber}><dt>{label}</dt><dd>{value}</dd><dd className={styles.muted}>{note}</dd></dl>
        </Card>
      ))}
    </section>
  );
}
