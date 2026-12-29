import { useRef, useState } from "react";
import type { CreatedInvite } from "@/api/types";
import { Button, Field, Input } from "@/components/ui";
import { expiryDate, inviteLink } from "./invite";
import styles from "./teams.module.css";

const COPY_TEXT = { idle: "", copied: "Link copied.", failed: "Copy did not work. The link is selected, so copy it by hand." };

/** Shows a new invite link once, with a copy button. */
export function InviteLink({ invite, onDone }: { invite: CreatedInvite; onDone: () => void }) {
  const [copyState, setCopyState] = useState<keyof typeof COPY_TEXT>("idle");
  const input = useRef<HTMLInputElement>(null);
  const link = inviteLink(invite.token);

  /** Copies the link, or selects it when the browser refuses. */
  const copy = async () => {
    try {
      await navigator.clipboard.writeText(link);
      setCopyState("copied");
    } catch {
      input.current?.select();
      setCopyState("failed");
    }
  };

  return (
    <div className={styles.dialogBody}>
      <p>Send this link to <strong>{invite.email}</strong>. It works once and ends on {expiryDate(invite.expires_at)}.</p>
      <Field label="Invite link"><Input ref={input} readOnly value={link} onFocus={(event) => event.target.select()} /></Field>
      <p><strong>Copy it now. This link cannot be shown again.</strong></p>
      <div className={styles.dialogActions}>
        <p role="status" className={styles.copyStatus}>{COPY_TEXT[copyState]}</p>
        <Button onClick={onDone}>Done</Button>
        <Button variant="primary" onClick={() => void copy()}>Copy link</Button>
      </div>
    </div>
  );
}
