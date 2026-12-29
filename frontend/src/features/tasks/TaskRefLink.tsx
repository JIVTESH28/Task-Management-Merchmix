import { Link, useLocation } from "react-router";
import type { TaskRef } from "@/api/types";
import styles from "./TaskPanel.module.css";

/** Opens another task in the same panel. */
export function TaskRefLink({ task }: { task: TaskRef }) {
  const { search } = useLocation();
  return <Link className={styles.ref} to={{ pathname: `../task/${task.id}`, search }}>{task.title}</Link>;
}
