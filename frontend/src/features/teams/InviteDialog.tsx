import { useState, type FormEvent } from "react";
import { useCreateInvite, type NewInvite } from "@/api/invites";
import type { Role, Team } from "@/api/types";
import { Button, Dialog, Dropdown, Field, FormError, Input, useSubmit } from "@/components/ui";
import { CheckList } from "./CheckList";
import { checkInvite, type InviteErrors } from "./invite";
import { InviteLink } from "./InviteLink";
import styles from "./teams.module.css";

const ROLES: { value: Role; label: string }[] = [
  { value: "staff", label: "Staff: own tasks only" },
  { value: "admin", label: "Admin: full access" },
];
const BLANK: NewInvite = { full_name: "", email: "", role: "staff", team_ids: [] };

interface InviteFormProps { teams: Team[]; busy: boolean; error?: string; onSave: (invite: NewInvite) => void; onCancel: () => void }

/** Collects a name, email, role and teams. Calls onSave only when the fields are valid. */
function InviteForm({ teams, busy, error, onSave, onCancel }: InviteFormProps) {
  const [form, setForm] = useState(BLANK);
  const [errors, setErrors] = useState<InviteErrors>({});
  /** Replaces some of the form's fields. */
  const change = (fields: Partial<NewInvite>) => setForm((current) => ({ ...current, ...fields }));
  /** Checks the fields, then passes the trimmed invite on. */
  const save = (event: FormEvent) => {
    event.preventDefault();
    const found = checkInvite(form);
    setErrors(found);
    if (Object.keys(found).length === 0) onSave({ ...form, full_name: form.full_name.trim(), email: form.email.trim() });
  };
  return (
    <form className={styles.dialogBody} onSubmit={save} noValidate>
      <Field label="Full name" error={errors.full_name}>
        <Input value={form.full_name} onChange={(event) => change({ full_name: event.target.value })} autoComplete="off" autoFocus />
      </Field>
      <Field label="Email" error={errors.email}>
        <Input type="email" value={form.email} onChange={(event) => change({ email: event.target.value })} autoComplete="off" />
      </Field>
      <Field label="Role">
        <Dropdown label="Role" value={form.role} options={ROLES} onChange={(role) => change({ role })} />
      </Field>
      {teams.length > 0 && (
        <CheckList legend="Teams" selected={form.team_ids} onChange={(team_ids) => change({ team_ids })}
          choices={teams.map((team) => ({ value: team.id, label: team.name }))} />
      )}
      <FormError>{error}</FormError>
      <div className={styles.dialogActions}>
        <Button disabled={busy} onClick={onCancel}>Cancel</Button>
        <Button type="submit" variant="primary" loading={busy}>Create link</Button>
      </div>
    </form>
  );
}

/** Creates an invite, then shows its one-time link. Stays open until the link has arrived. */
export function InviteDialog({ teams, onClose }: { teams: Team[]; onClose: () => void }) {
  const createInvite = useCreateInvite();
  const { submit, busy } = useSubmit(createInvite.mutateAsync);
  const [closeTries, setCloseTries] = useState(0);
  /** Closes the dialog. While saving it draws the dialog again, because Escape has already hidden it. */
  const close = () => busy ? setCloseTries((count) => count + 1) : onClose();
  const invite = createInvite.data;
  return (
    <Dialog key={closeTries} open onClose={close} title={invite ? "Invite ready" : "Invite person"}>
      {invite
        ? <InviteLink invite={invite} onDone={onClose} />
        : <InviteForm teams={teams} busy={busy} error={createInvite.error?.message} onSave={(form) => void submit(form)} onCancel={close} />}
    </Dialog>
  );
}
