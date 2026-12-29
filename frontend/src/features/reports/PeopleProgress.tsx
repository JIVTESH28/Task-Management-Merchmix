import type { Progress } from "@/api/types";
import { Avatar, Card } from "@/components/ui";
import { percent } from "./reportData";
import styles from "./reports.module.css";

interface PeopleProgressProps { title: string; people: Progress["by_assignee"] }

/** Lists each person with a progress bar, tasks done out of total, and overdue tasks. */
export function PeopleProgress({ title, people }: PeopleProgressProps) {
  return (
    <section className={styles.wide} aria-label={title}>
      <Card>
        <div className={styles.card}>
          <header><h2>{title}</h2><p className={styles.muted}>Tasks done out of all assigned tasks.</p></header>
          {people.length === 0 && <p className={styles.muted}>No tasks are assigned yet.</p>}
          <ul className={styles.people}>
            {people.map((person) => (
              <li key={person.email}>
                <Avatar name={person.full_name} />
                <div><strong>{person.full_name}</strong><small>{person.email}</small></div>
                <div className={styles.meter} aria-hidden="true"><i style={{ width: `${percent(person.completed, person.total)}%` }} /></div>
                <div className={styles.peopleCount}>
                  <strong>{person.completed} of {person.total} done</strong>
                  <small>{person.overdue} overdue</small>
                </div>
              </li>
            ))}
          </ul>
        </div>
      </Card>
    </section>
  );
}
