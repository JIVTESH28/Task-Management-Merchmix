import { useState } from "react";
import { useBoardTasks } from "@/api/boards";
import { useAddLink } from "@/api/tasks";
import type { LinkKind, Task } from "@/api/types";
import { Button, Dropdown, FormError, useSubmit } from "@/components/ui";
import styles from "./TaskPanel.module.css";

type Choice = LinkKind | "blocked_by";

const CHOICES: { value: Choice; label: string }[] = [
  { value: "blocks", label: "Blocks" },
  { value: "blocked_by", label: "Blocked by" },
  { value: "relates_to", label: "Relates to" },
  { value: "duplicates", label: "Duplicates" },
];
const NO_FILTER = { person: null, priority: null };

/** Links the task to another one on the same board. */
export function AddLink({ task, linkedIds }: { task: Task; linkedIds: string[] }) {
  const [choice, setChoice] = useState<Choice>("blocks");
  const [targetId, setTargetId] = useState<string | null>(null);
  const { data } = useBoardTasks(task.board_id, NO_FILTER);
  const { mutateAsync } = useAddLink();
  const options = (data?.tasks ?? [])
    .filter(({ id }) => id !== task.id && !linkedIds.includes(id))
    .map(({ id, title }) => ({ value: id, label: title }));

  const { submit, busy, error } = useSubmit(async () => {
    if (!targetId) return;
    // The API has no "blocked by" kind: it is a "blocks" link made from the other task.
    await mutateAsync(choice === "blocked_by"
      ? { from: targetId, to: task.id, kind: "blocks" }
      : { from: task.id, to: targetId, kind: choice });
    setTargetId(null);
  });

  return (
    <div className={styles.addLink}>
      <Dropdown label="Kind of link" value={choice} options={CHOICES} onChange={setChoice} />
      <Dropdown label="Task to link" placeholder="Choose a task" value={targetId} options={options} onChange={setTargetId} />
      <Button loading={busy} disabled={!targetId} onClick={() => void submit()}>Link</Button>
      <FormError>{error instanceof Error && error.message}</FormError>
    </div>
  );
}
