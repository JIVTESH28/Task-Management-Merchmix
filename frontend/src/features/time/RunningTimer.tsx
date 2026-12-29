import { Link } from "react-router";
import { useTimer } from "@/api/time";
import { Clock } from "./Clock";
import { StopButton } from "./StopButton";
import styles from "./time.module.css";

/** The small chip with the running timer, its task and a Stop button. Renders nothing while no timer runs. */
export function RunningTimer() {
  const entry = useTimer().data?.entry;
  if (!entry?.started_at) return null;
  return (
    <div className={styles.chip} role="group" aria-label="Running timer">
      <Clock startedAt={entry.started_at} />
      <Link to={`/my-tasks/task/${entry.task_id}`} title={entry.task_title}>{entry.task_title}</Link>
      <StopButton />
    </div>
  );
}
