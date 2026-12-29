import { useState } from "react";
import { useNavigate } from "react-router";
import { hasAccount, hasNoAnswer, isBadPassword, isDeadInvite, useInvitePreview } from "@/api/invites";
import { Card, ErrorState, Skeleton, useToast } from "@/components/ui";
import { InviteProblem, type InviteProblemKind } from "./InviteProblem";
import { PasswordForm } from "./PasswordForm";
import { useInviteToken } from "./useInviteToken";
import styles from "./invites.module.css";

/** Loads the invite behind a token and lets the person choose a password. */
function InviteContent({ token }: { token: string }) {
  const preview = useInvitePreview(token);
  const [refused, setRefused] = useState<InviteProblemKind | null>(null);
  const [unanswered, setUnanswered] = useState(false);
  const navigate = useNavigate();
  const toast = useToast();

  /** Sends the new person to sign in. */
  const finish = () => {
    toast({ title: "Your account is ready", text: "Sign in with your new password." });
    void navigate("/login", { replace: true });
  };
  /** Remembers a lost answer and says when the link is refused. After a lost answer the account may exist. */
  const fail = (error: Error) => {
    if (hasNoAnswer(error)) setUnanswered(true);
    if (isDeadInvite(error) && !isBadPassword(error)) setRefused(unanswered || hasAccount(error) ? "mayHaveAccount" : "dead");
  };

  if (!token) return <InviteProblem kind="missing" />;
  if (refused) return <InviteProblem kind={refused} />;
  if (isDeadInvite(preview.error)) return <InviteProblem kind="dead" />;
  if (preview.isPending) return <Skeleton variant="panel" label="Loading invite" />;
  if (preview.isError) return <ErrorState error={preview.error} onRetry={() => void preview.refetch()} />;
  return (
    <div className={styles.card}>
      <h1>Welcome, {preview.data.full_name}</h1>
      <p className={styles.muted}>Choose a password to join Taskboard.</p>
      <PasswordForm token={token} person={preview.data} onAccepted={finish} onFailed={fail} />
    </div>
  );
}

/** The public page where an invited person creates their account. */
export default function AcceptInvitePage() {
  const token = useInviteToken();
  return (
    <main className={styles.page}>
      <div className={styles.box}><Card><InviteContent key={token} token={token} /></Card></div>
    </main>
  );
}
