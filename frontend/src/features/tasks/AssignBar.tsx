import { useState } from "react";
import { useAssignTasks } from "@/api/tasks";
import { usePeople } from "@/api/teams";
import { Button, Dropdown, useErrorToast, useSubmit, useToast } from "@/components/ui";
import styles from "./AllTasksPage.module.css";

/** Assigns the selected tasks to one person. Calls onAssigned after the API agreed. */
export function AssignBar({ taskIds, onAssigned }: { taskIds: string[]; onAssigned: () => void }) {
  const [email, setEmail] = useState<string | null>(null);
  const { data: people = [], isError } = usePeople();
  const { mutateAsync } = useAssignTasks();
  const toast = useToast();
  const showError = useErrorToast();
  const name = people.find((person) => person.email === email)?.full_name;

  /** Sends the assignment and reports how it went. */
  const assign = async () => {
    if (!email) return;
    try {
      const { assigned_count: count } = await mutateAsync({ task_ids: taskIds, assignee_email: email });
      toast({ title: `${count} ${count === 1 ? "task" : "tasks"} assigned`, text: `${name} will be notified.` });
      onAssigned();
    } catch (error) {
      showError("Nothing was assigned", error, () => void assign());
    }
  };
  const { submit, busy } = useSubmit(assign);

  return (
    <div className={styles.bar}>
      <span className={styles.count} aria-live="polite">{taskIds.length} selected</span>
      <div className={styles.person}>
        <Dropdown
          label="Assign to" placeholder={isError ? "People did not load" : "Choose a person"} value={email}
          options={people.map((person) => ({ value: person.email, label: person.full_name }))} onChange={setEmail}
        />
      </div>
      <Button variant="primary" disabled={!email || taskIds.length === 0} loading={busy} onClick={() => void submit()}>Assign</Button>
    </div>
  );
}
