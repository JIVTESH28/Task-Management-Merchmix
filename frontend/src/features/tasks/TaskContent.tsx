import { useStatusBook } from "@/api/statuses";
import { openBlockers } from "@/api/tasks";
import type { TaskDetail } from "@/api/types";
import { useSession } from "@/app/session";
import { StatusDropdown } from "@/components/tasks/StatusDropdown";
import { Field } from "@/components/ui";
import { AssigneeField } from "./AssigneeField";
import { LinkedTasks } from "./LinkedTasks";
import { Subtasks } from "./Subtasks";
import { TaskFacts } from "./TaskFacts";
import { TaskForm } from "./TaskForm";
import styles from "./TaskPanel.module.css";
import { TaskRefLink } from "./TaskRefLink";

/** Everything about one task. Admins can edit it. Staff can only change the status. */
export function TaskContent({ detail }: { detail: TaskDetail }) {
  const { task, parent, subtasks, links } = detail;
  const isAdmin = useSession().user?.role === "admin";
  const { isDone } = useStatusBook();
  const blockers = openBlockers(detail, isDone);
  return (
    <>
      {parent && <p className={styles.parent}>Part of <TaskRefLink task={parent} /></p>}
      {!isAdmin && <h2>{task.title}</h2>}
      {blockers.length > 0 && !isDone(task.status) && (
        <p className={styles.warning}>
          Blocked by {blockers.length} open {blockers.length === 1 ? "task" : "tasks"}. You can still finish this one.
        </p>
      )}
      <div className={styles.pair}>
        <Field label="Status"><StatusDropdown task={task} /></Field>
        {isAdmin && <AssigneeField task={task} />}
      </div>
      {isAdmin ? <TaskForm task={task} /> : <TaskFacts task={task} />}
      {!task.parent_id && <Subtasks task={task} subtasks={subtasks} canAdd={isAdmin} />}
      <LinkedTasks task={task} links={links} canEdit={isAdmin} />
    </>
  );
}
