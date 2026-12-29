import { useState, type FormEvent } from "react";
import { useCreateTeam } from "@/api/teams";
import type { Team } from "@/api/types";
import { Button, Dialog, Field, FormError, Input, useSubmit, useToast } from "@/components/ui";
import styles from "./teams.module.css";

interface CreateTeamDialogProps { onClose: () => void; onCreated: (team: Team) => void }

/** Asks for a team name and creates the team. Passes the new team to onCreated. */
export function CreateTeamDialog({ onClose, onCreated }: CreateTeamDialogProps) {
  const [name, setName] = useState("");
  const [missing, setMissing] = useState(false);
  const createTeam = useCreateTeam();
  const toast = useToast();
  const { submit, busy } = useSubmit((teamName: string) => createTeam.mutateAsync(teamName, {
    onSuccess: (team) => { toast({ title: "Team created", text: team.name }); onCreated(team); },
  }));

  /** Checks the name, then creates the team. */
  const save = (event: FormEvent) => {
    event.preventDefault();
    const trimmed = name.trim();
    setMissing(!trimmed);
    if (trimmed) void submit(trimmed);
  };

  return (
    <Dialog open onClose={onClose} title="New team">
      <form className={styles.dialogBody} onSubmit={save} noValidate>
        <Field label="Team name" error={missing ? "Enter a team name." : null}>
          <Input value={name} onChange={(event) => setName(event.target.value)} autoFocus />
        </Field>
        <FormError>{createTeam.error?.message}</FormError>
        <div className={styles.dialogActions}>
          <Button onClick={onClose}>Cancel</Button>
          <Button type="submit" variant="primary" loading={busy}>Create team</Button>
        </div>
      </form>
    </Dialog>
  );
}
