import { useState } from "react";
import { ApiError } from "@/api/client";
import { useCreateTask } from "@/api/tasks";
import { useSession } from "@/app/session";
import { Button, Icon, useErrorToast, useSubmit, useToast } from "@/components/ui";
import { NewTaskDialog } from "./NewTaskDialog";

/** Starts a new task. Admins get the form. For staff the API decides, and its answer is shown. */
export function NewTaskButton({ boardId }: { boardId?: string }) {
  const { user } = useSession();
  return user?.role === "admin" ? <AdminButton boardId={boardId} /> : <StaffButton />;
}

/** Opens the new task form. */
function AdminButton({ boardId }: { boardId?: string }) {
  const [open, setOpen] = useState(false);
  return (
    <>
      <Button variant="primary" onClick={() => setOpen(true)}><Icon name="plus" size={16} />New task</Button>
      {open && <NewTaskDialog boardId={boardId} onClose={() => setOpen(false)} />}
    </>
  );
}

/** Asks the API to create a task and shows why it refused. */
function StaffButton() {
  const { mutateAsync } = useCreateTask();
  const toast = useToast();
  const showError = useErrorToast();
  const { submit, busy } = useSubmit(async () => {
    try {
      await mutateAsync({ title: "New task" });
      toast({ title: "Task created" });
    } catch (error) {
      if (!(error instanceof ApiError && error.status === 403)) return showError("The task was not created", error);
      toast({ title: "You cannot create tasks", text: `${error.message} Ask an admin to add it for you.`, kind: "error", keep: true });
    }
  });
  return <Button onClick={() => void submit()} loading={busy}><Icon name="plus" size={16} />New task</Button>;
}
