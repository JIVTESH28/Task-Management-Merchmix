import { useState } from "react";
import { useAddMembers, usePeople } from "@/api/teams";
import type { Team, User } from "@/api/types";
import { Button, Dialog, ErrorState, FormError, Skeleton, useSubmit, useToast } from "@/components/ui";
import { CheckList } from "./CheckList";
import styles from "./teams.module.css";

interface AddPeopleDialogProps { team: Team; members: User[]; onClose: () => void }

/** Shows people who are not in the team yet and adds the ticked ones. */
export function AddPeopleDialog({ team, members, onClose }: AddPeopleDialogProps) {
  const [selected, setSelected] = useState<string[]>([]);
  const people = usePeople();
  const addMembers = useAddMembers(team.id);
  const toast = useToast();
  const memberIds = new Set(members.map((member) => member.id));
  const choices = (people.data ?? [])
    .filter((person) => !memberIds.has(person.id))
    .map((person) => ({ value: person.id, label: person.full_name, hint: person.email }));
  const { submit, busy } = useSubmit(() => addMembers.mutateAsync(selected, {
    onSuccess: () => { toast({ title: `Added to ${team.name}`, text: `People added: ${selected.length}` }); onClose(); },
  }));

  return (
    <Dialog open onClose={onClose} title={`Add people to ${team.name}`}>
      <div className={styles.dialogBody}>
        {people.isPending && <Skeleton variant="list" label="Loading people" />}
        {people.isError && !people.data && <ErrorState error={people.error} onRetry={() => void people.refetch()} />}
        {people.data && (choices.length > 0
          ? <CheckList legend="People" choices={choices} selected={selected} onChange={setSelected} />
          : <p>Everyone is already here. Invite a new person to add them.</p>)}
        <FormError>{addMembers.error?.message}</FormError>
        <div className={styles.dialogActions}>
          <Button onClick={onClose}>Cancel</Button>
          <Button variant="primary" disabled={selected.length === 0} loading={busy} onClick={() => void submit()}>Add people</Button>
        </div>
      </div>
    </Dialog>
  );
}
