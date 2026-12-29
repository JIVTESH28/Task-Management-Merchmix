import { useAssignTasks } from "@/api/tasks";
import { usePeople } from "@/api/teams";
import type { Task } from "@/api/types";
import { Dropdown, Field, useErrorToast, useToast } from "@/components/ui";

/** Shows who has the task and assigns it to someone else. */
export function AssigneeField({ task }: { task: Task }) {
  const { data: people = [] } = usePeople();
  const { mutate, isPending, variables } = useAssignTasks();
  const toast = useToast();
  const showError = useErrorToast();

  /** Assigns the task to a person by email. */
  const assign = (assignee_email: string) => mutate({ task_ids: [task.id], assignee_email }, {
    onSuccess: ({ tasks }) => toast({ title: "Task assigned", text: `${tasks[0]?.assigned_to_name ?? assignee_email} will be notified.` }),
    onError: (error) => showError("The task was not assigned", error, () => assign(assignee_email)),
  });

  return (
    <Field label="Assigned to">
      <Dropdown
        label="Assigned to" placeholder={task.assigned_to_name ?? "Nobody"} disabled={isPending}
        value={isPending ? variables.assignee_email : task.assigned_to}
        options={people.map(({ email, full_name }) => ({ value: email, label: full_name }))} onChange={assign}
      />
    </Field>
  );
}
