import { useState, type FormEvent } from "react";
import { useAddStatus, useChangeStatus, useRemoveStatus } from "@/api/statuses";
import type { StatusCategory, StatusInfo } from "@/api/types";
import { Button, Dialog, Dropdown, Field, FormError, Input, useSubmit } from "@/components/ui";
import styles from "./dialogs.module.css";

const MAX_NAME = 40;
const CATEGORIES: { value: StatusCategory; label: string }[] = [
  { value: "todo", label: "To do" },
  { value: "active", label: "In progress" },
  { value: "done", label: "Done" },
];

/** The form for a new status column. */
export function AddStatusDialog({ onClose }: { onClose: () => void }) {
  const [name, setName] = useState("");
  const [category, setCategory] = useState<StatusCategory>("active");
  const { mutateAsync } = useAddStatus();
  const { submit, busy, error } = useSubmit(async () => {
    await mutateAsync({ name: name.trim(), category });
    onClose();
  });

  /** Sends the form when it has a name. */
  const onSubmit = (event: FormEvent) => {
    event.preventDefault();
    if (name.trim()) void submit();
  };

  return (
    <Dialog open onClose={onClose} title="Add status">
      <form className={styles.form} onSubmit={onSubmit}>
        <Field label="Name"><Input value={name} onChange={(event) => setName(event.target.value)} required maxLength={MAX_NAME} placeholder="In test" autoFocus /></Field>
        <Field label="Counts as"><Dropdown label="Counts as" value={category} options={CATEGORIES} onChange={setCategory} /></Field>
        <p className={styles.note}>All boards get this column. What it counts as cannot be changed later.</p>
        <FormError>{error instanceof Error && error.message}</FormError>
        <div className={styles.actions}>
          <Button onClick={onClose}>Cancel</Button>
          <Button type="submit" variant="primary" loading={busy} disabled={!name.trim()}>Add status</Button>
        </div>
      </form>
    </Dialog>
  );
}

/** Renames, moves or deletes one status. `statuses` is the full list in board order. */
export function EditStatusDialog({ status, statuses, onClose }: { status: StatusInfo; statuses: StatusInfo[]; onClose: () => void }) {
  const [name, setName] = useState(status.name);
  const { mutateAsync: change } = useChangeStatus(status.key);
  const { mutateAsync: remove } = useRemoveStatus(status.key);
  const { submit, busy, error } = useSubmit(async (action: () => Promise<unknown>) => {
    await action();
    onClose();
  });
  const index = statuses.findIndex(({ key }) => key === status.key);
  const canRename = name.trim() !== "" && name.trim() !== status.name;
  /** Moves the status in front of the one at the given place, or to the end. */
  const moveBefore = (place: number) => void submit(() => change({ before_key: statuses[place]?.key ?? null }));

  /** Saves a changed name. */
  const onSubmit = (event: FormEvent) => {
    event.preventDefault();
    if (canRename) void submit(() => change({ name: name.trim() }));
  };

  return (
    <Dialog open onClose={onClose} title={`Edit ${status.name}`}>
      <form className={styles.form} onSubmit={onSubmit}>
        <Field label="Name"><Input value={name} onChange={(event) => setName(event.target.value)} required maxLength={MAX_NAME} autoFocus /></Field>
        <div className={styles.pair}>
          <Button disabled={busy || index <= 0} onClick={() => moveBefore(index - 1)}>Move left</Button>
          <Button disabled={busy || index === statuses.length - 1} onClick={() => moveBefore(index + 2)}>Move right</Button>
        </div>
        {status.built_in && <p className={styles.note}>This status is built in, so it cannot be deleted.</p>}
        <FormError>{error instanceof Error && error.message}</FormError>
        <div className={styles.actions}>
          {!status.built_in && <Button variant="danger" className={styles.apart} disabled={busy} onClick={() => void submit(remove)}>Delete</Button>}
          <Button onClick={onClose}>Cancel</Button>
          <Button type="submit" variant="primary" loading={busy} disabled={!canRename}>Save</Button>
        </div>
      </form>
    </Dialog>
  );
}
