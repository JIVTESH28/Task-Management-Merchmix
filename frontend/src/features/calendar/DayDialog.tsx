import type { Calendar, Task } from "@/api/types";
import { longDay } from "@/components/planning/days";
import { Button, Dialog } from "@/components/ui";
import styles from "./calendar.module.css";
import { DayTotals } from "./DayTotals";
import { TaskBar } from "./TaskBar";

interface DayDialogProps { day: string; today: string; tasks: Task[]; total?: Calendar["days"][number]; onClose: () => void }

/** Lists every task of one day. Opening a task closes the list. */
export function DayDialog({ day, today, tasks, total, onClose }: DayDialogProps) {
  return (
    <Dialog open onClose={onClose} title={longDay(day)}>
      <div className={styles.dayList}>
        <DayTotals day={total} className={styles.mute} />
        {tasks.length === 0 && <p>No tasks on this day.</p>}
        {tasks.map((task) => <TaskBar key={task.id} task={task} today={today} onClick={onClose} />)}
        <Button onClick={onClose}>Close</Button>
      </div>
    </Dialog>
  );
}
