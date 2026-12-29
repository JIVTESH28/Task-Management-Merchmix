import { formatClock } from "@/components/planning/duration";
import styles from "./time.module.css";
import { useNow } from "./useNow";

/** Shows the time since `startedAt`, live. Browsers may slow the ticks of a hidden tab, but the time stays right. */
export function Clock({ startedAt }: { startedAt: string }) {
  return <time role="timer" className={styles.clock}>{formatClock(startedAt, useNow())}</time>;
}
