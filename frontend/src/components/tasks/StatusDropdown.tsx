import { useStatusBook } from "@/api/statuses";
import { useUpdateTask } from "@/api/tasks";
import type { Status, Task } from "@/api/types";
import { Dropdown, useErrorToast } from "@/components/ui";
import { useBlockerWarning } from "./useBlockerWarning";

/** Changes a task's status. Shows the new one at once and goes back if saving fails. */
export function StatusDropdown({ task }: { task: Pick<Task, "id" | "title" | "status"> }) {
  const { mutate, isPending, variables } = useUpdateTask(task.id);
  const { options, nameOf, isDone } = useStatusBook();
  const showError = useErrorToast();
  const warnAboutBlockers = useBlockerWarning();

  /** Saves the status and reports a failure with a way to try again. */
  const save = (status: Status) => mutate({ status }, {
    onSuccess: () => { if (isDone(status) && !isDone(task.status)) void warnAboutBlockers(task.id); },
    onError: (error) => showError("The status was not changed", error, () => save(status)),
  });

  return (
    <Dropdown
      label={`Status of ${task.title}`}
      value={(isPending && variables.status) || task.status}
      placeholder={nameOf(task.status)}
      options={options}
      onChange={save}
    />
  );
}
