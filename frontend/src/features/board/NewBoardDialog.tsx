import { useState, type FormEvent } from "react";
import { useCreateBoard } from "@/api/boards";
import { useTeams } from "@/api/teams";
import { Button, Dialog, Dropdown, Field, FormError, Input, useSubmit } from "@/components/ui";
import styles from "./NewBoardDialog.module.css";

/** The form for a new board. Calls onCreated with its ID. */
export function NewBoardDialog({ onClose, onCreated }: { onClose: () => void; onCreated: (id: string) => void }) {
  const [name, setName] = useState("");
  const [chosenTeam, setTeam] = useState<string | null>(null);
  const { data: teams = [], isError } = useTeams();
  const { mutateAsync } = useCreateBoard();
  const team = chosenTeam ?? teams[0]?.id;
  const ready = name.trim() !== "" && team !== undefined;

  const { submit, busy, error } = useSubmit(async () => {
    if (!team) return;
    const board = await mutateAsync({ team_id: team, name: name.trim() });
    onCreated(board.id);
  });

  /** Sends the form when it is complete. */
  const onSubmit = (event: FormEvent) => {
    event.preventDefault();
    if (ready) void submit();
  };

  return (
    <Dialog open onClose={onClose} title="New board">
      <form className={styles.form} onSubmit={onSubmit}>
        <Field label="Name"><Input value={name} onChange={(event) => setName(event.target.value)} required maxLength={100} autoFocus /></Field>
        <Field label="Team" error={isError ? "The teams did not load. Close this and try again." : null}>
          <Dropdown label="Team" value={team ?? null} options={teams.map((item) => ({ value: item.id, label: item.name }))} onChange={setTeam} />
        </Field>
        <FormError>{error instanceof Error && error.message}</FormError>
        <div className={styles.actions}>
          <Button onClick={onClose}>Cancel</Button>
          <Button type="submit" variant="primary" loading={busy} disabled={!ready}>Create board</Button>
        </div>
      </form>
    </Dialog>
  );
}
