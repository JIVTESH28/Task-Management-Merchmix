import { useState } from "react";
import { useCancelInvite, useInvites } from "@/api/invites";
import type { Invite } from "@/api/types";
import { Button, EmptyState, ErrorState, LoadingState, useSubmit, useToast } from "@/components/ui";
import { ConfirmDialog } from "./ConfirmDialog";
import { expiryDate } from "./invite";
import { PersonList, PersonRow } from "./PersonList";
import styles from "./teams.module.css";

/** Confirms and cancels one pending invite. */
function CancelInviteDialog({ invite, onClose }: { invite: Invite; onClose: () => void }) {
  const cancelInvite = useCancelInvite();
  const toast = useToast();
  const { submit, busy } = useSubmit(() => cancelInvite.mutateAsync(invite.id, {
    onSuccess: () => { toast({ title: "Invite cancelled", text: invite.email }); onClose(); },
  }));
  return (
    <ConfirmDialog title={`Cancel the invite for ${invite.full_name}?`} confirmLabel="Cancel invite" cancelLabel="Keep it"
      loading={busy} error={cancelInvite.error} onConfirm={() => void submit()} onClose={onClose}>
      The link stops working at once.
    </ConfirmDialog>
  );
}

/** Lists invites nobody has accepted yet, each with a cancel action. */
export function PendingInvites() {
  const invites = useInvites();
  const [cancelling, setCancelling] = useState<Invite | null>(null);
  return (
    <section className={styles.section} aria-label="Pending invites">
      <header className={styles.sectionHeader}><h2>Pending invites</h2></header>
      {invites.isPending && <LoadingState label="Loading invites" rows={2} />}
      {invites.isError && !invites.data && <ErrorState error={invites.error} onRetry={() => void invites.refetch()} />}
      {invites.data?.length === 0 && <EmptyState title="No pending invites" text="People you invite show here until they join." />}
      {invites.data && invites.data.length > 0 && (
        <PersonList>
          {invites.data.map((invite) => (
            <PersonRow key={invite.id} name={invite.full_name} role={invite.role}
              detail={`${invite.email}, link ends ${expiryDate(invite.expires_at)}`}>
              <Button variant="ghost" aria-label={`Cancel invite for ${invite.full_name}`} onClick={() => setCancelling(invite)}>Cancel</Button>
            </PersonRow>
          ))}
        </PersonList>
      )}
      {cancelling && <CancelInviteDialog invite={cancelling} onClose={() => setCancelling(null)} />}
    </section>
  );
}
