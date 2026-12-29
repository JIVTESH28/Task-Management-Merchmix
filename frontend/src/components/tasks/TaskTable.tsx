import { Link, useLocation } from "react-router";
import type { Task } from "@/api/types";
import { PriorityTag } from "@/components/ui";
import { DueDate } from "./DueDate";
import { StatusDropdown } from "./StatusDropdown";
import styles from "./tasks.module.css";

export interface Selection {
  ids: ReadonlySet<string>;
  /** Replaces the whole selection. */
  onChange: (ids: ReadonlySet<string>) => void;
}

interface Props {
  tasks: Task[];
  showAssignee?: boolean;
  selection?: Selection;
}

/** Lists tasks in a table with a status dropdown in each row. Give `selection` to add checkboxes. */
export function TaskTable({ tasks, showAssignee = false, selection }: Props) {
  const allChosen = tasks.length > 0 && tasks.every(({ id }) => selection?.ids.has(id));
  return (
    <table className={styles.table} data-selectable={selection ? true : undefined}>
      <thead>
        <tr>
          {selection && (
            <th className={styles.check}>
              <input
                type="checkbox" aria-label="Select all on this page" checked={allChosen}
                onChange={() => selection.onChange(new Set(allChosen ? [] : tasks.map(({ id }) => id)))}
              />
            </th>
          )}
          <th>Task</th>
          <th className={styles.priority}>Priority</th>
          <th className={styles.status}>Status</th>
          <th className={styles.wide}>Due</th>
          {showAssignee && <th className={styles.wide}>Assigned to</th>}
        </tr>
      </thead>
      <tbody>
        {tasks.map((task) => <Row key={task.id} task={task} showAssignee={showAssignee} selection={selection} />)}
      </tbody>
    </table>
  );
}

/** Returns a copy of the set with the ID added, or removed when it was there. */
function toggled(ids: ReadonlySet<string>, id: string): ReadonlySet<string> {
  const next = new Set(ids);
  if (!next.delete(id)) next.add(id);
  return next;
}

/** One task in the table. */
function Row({ task, showAssignee, selection }: { task: Task } & Pick<Props, "showAssignee" | "selection">) {
  const { search } = useLocation();
  const chosen = selection?.ids.has(task.id) ?? false;
  return (
    <tr className={chosen ? styles.chosen : undefined}>
      {selection && (
        <td className={styles.check}>
          <input
            type="checkbox" aria-label={`Select ${task.title}`} checked={chosen}
            onChange={() => selection.onChange(toggled(selection.ids, task.id))}
          />
        </td>
      )}
      <td>
        <Link to={{ pathname: `task/${task.id}`, search }} className={styles.title}>{task.title}</Link>
        {task.description && <small className={styles.description}>{task.description}</small>}
        <small className={styles.narrow}><DueDate task={task} /></small>
      </td>
      <td><PriorityTag priority={task.priority} /></td>
      <td className={styles.status}><StatusDropdown task={task} /></td>
      <td className={styles.wide}><DueDate task={task} /></td>
      {showAssignee && (
        <td className={styles.wide}>{task.assigned_to_name ?? <span className={styles.mute}>Unassigned</span>}</td>
      )}
    </tr>
  );
}
