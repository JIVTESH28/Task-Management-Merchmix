import { useState } from "react";
import { useRemoveMember, useTeamMembers } from "@/api/teams";
import type { Team, User } from "@/api/types";
import { Button, EmptyState, ErrorState, LoadingState, useSubmit, useToast } from "@/components/ui";
import { AddPeopleDialog } from "./AddPeopleDialog";
import { ConfirmDialog } from "./ConfirmDialog";
import { PersonList, PersonRow } from "./PersonList";
import styles from "./teams.module.css";

interface RemoveMemberDialogProps { team: Team; member: User; onClose: () => void }

/** Confirms and removes one person from a team. */
function RemoveMemberDialog({ team, member, onClose }: RemoveMemberDialogProps) {
  const removeMember = useRemoveMember(team.id);
  const toast = useToast();
  const { submit, busy } = useSubmit(() => removeMember.mutateAsync(member.id, {
    onSuccess: () => { toast({ title: "Person removed", text: `${member.full_name} left ${team.name}.` }); onClose(); },
  }));
  return (
    <ConfirmDialog title={`Remove ${member.full_name}?`} confirmLabel="Remove" cancelLabel="Keep"
      loading={busy} error={removeMember.error} onConfirm={() => void submit()} onClose={onClose}>
      They lose access to the boards of {team.name}. Their account stays.
    </ConfirmDialog>
  );
}

/** Shows the members of one team, with actions to add and remove people. */
export function TeamMembers({ team }: { team: Team }) {
  const members = useTeamMembers(team.id);
  const [adding, setAdding] = useState(false);
  const [removing, setRemoving] = useState<User | null>(null);
  return (
    <section className={styles.section} aria-label={`People in ${team.name}`}>
      <header className={styles.sectionHeader}>
        <h2>{team.name}</h2>
        <Button disabled={!members.data} onClick={() => setAdding(true)}>Add people</Button>
      </header>
      {members.isPending && <LoadingState label="Loading people" rows={3} />}
      {members.isError && !members.data && <ErrorState error={members.error} onRetry={() => void members.refetch()} />}
      {members.data?.length === 0 && <EmptyState title="Nobody here yet" text="Add people to start giving them tasks." />}
      {members.data && members.data.length > 0 && (
        <PersonList>
          {members.data.map((member) => (
            <PersonRow key={member.id} name={member.full_name} detail={member.email} role={member.role}>
              <Button variant="ghost" aria-label={`Remove ${member.full_name}`} onClick={() => setRemoving(member)}>Remove</Button>
            </PersonRow>
          ))}
        </PersonList>
      )}
      {adding && members.data && <AddPeopleDialog team={team} members={members.data} onClose={() => setAdding(false)} />}
      {removing && <RemoveMemberDialog team={team} member={removing} onClose={() => setRemoving(null)} />}
    </section>
  );
}
