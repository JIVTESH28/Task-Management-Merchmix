import type { Priority, Status } from "@/api/types";
import { PRIORITY_LABELS, STATUS_LABELS } from "./labels";
import styles from "./Tags.module.css";

/** A pill with the priority. Darker means more urgent. */
export function PriorityTag({ priority }: { priority: Priority }) {
  return <span className={`${styles.tag} ${styles[priority]}`}>{PRIORITY_LABELS[priority]}</span>;
}

/** A pill with the status. */
export function StatusTag({ status }: { status: Status }) {
  return <span className={`${styles.tag} ${status === "done" ? styles.medium : ""}`}>{STATUS_LABELS[status]}</span>;
}
