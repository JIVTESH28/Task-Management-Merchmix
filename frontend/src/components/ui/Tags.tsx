import { useStatusBook } from "@/api/statuses";
import type { Priority, Status } from "@/api/types";
import { PRIORITY_LABELS } from "./labels";
import styles from "./Tags.module.css";

/** A pill with the priority. Darker means more urgent. */
export function PriorityTag({ priority }: { priority: Priority }) {
  return <span className={`${styles.tag} ${styles[priority]}`}>{PRIORITY_LABELS[priority]}</span>;
}

/** A pill with the name of a status. Finished ones are grey. */
export function StatusTag({ status }: { status: Status }) {
  const { nameOf, isDone } = useStatusBook();
  return <span className={`${styles.tag} ${isDone(status) ? styles.medium : ""}`}>{nameOf(status)}</span>;
}
