import { useRemoveLink } from "@/api/tasks";
import type { Relation, Task, TaskLink } from "@/api/types";
import { Icon, StatusTag, useErrorToast } from "@/components/ui";
import { AddLink } from "./AddLink";
import styles from "./TaskPanel.module.css";
import { TaskRefLink } from "./TaskRefLink";

const RELATION_LABELS: Record<Relation, string> = {
  blocked_by: "Blocked by",
  blocks: "Blocks",
  relates_to: "Relates to",
  duplicates: "Duplicates",
  duplicated_by: "Duplicated by",
};
const RELATIONS = Object.keys(RELATION_LABELS) as Relation[];

/** Splits links into the relations that have any, in a fixed order. */
const grouped = (links: TaskLink[]) => RELATIONS
  .map((relation) => ({ relation, group: links.filter((link) => link.relation === relation) }))
  .filter(({ group }) => group.length > 0);

/** The tasks linked to this one, grouped by relation. Admins can add and remove links. */
export function LinkedTasks({ task, links, canEdit }: { task: Task; links: TaskLink[]; canEdit: boolean }) {
  return (
    <section className={styles.section} aria-label="Linked tasks">
      <header><h3>Linked tasks</h3></header>
      {grouped(links).map(({ relation, group }) => (
        <div key={relation}>
          <h4>{RELATION_LABELS[relation]}</h4>
          <ul>
            {group.map((link) => (
              <li key={link.id}>
                <TaskRefLink task={link.task} />
                <StatusTag status={link.task.status} />
                {canEdit && <RemoveLink taskId={task.id} link={link} />}
              </li>
            ))}
          </ul>
        </div>
      ))}
      {links.length === 0 && !canEdit && <p className={styles.mute}>None.</p>}
      {canEdit && <AddLink task={task} linkedIds={links.map((link) => link.task.id)} />}
    </section>
  );
}

/** A small button that removes one link and reports a failure. */
function RemoveLink({ taskId, link }: { taskId: string; link: TaskLink }) {
  const { mutate, isPending } = useRemoveLink(taskId);
  const showError = useErrorToast();
  /** Asks the API to remove the link. */
  const remove = () => mutate(link.id, { onError: (error) => showError("The link was not removed", error, remove) });
  return (
    <button type="button" className={styles.remove} disabled={isPending} aria-label={`Remove link to ${link.task.title}`} onClick={remove}>
      <Icon name="close" size={14} />
    </button>
  );
}
