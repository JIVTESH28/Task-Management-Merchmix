import { useState, type FormEvent } from "react";
import { useAddTime } from "@/api/time";
import { formatMinutes, parseDuration } from "@/components/planning/duration";
import { localDay } from "@/components/tasks/dates";
import { Button, Field, FormError, Input, useSubmit, useToast } from "@/components/ui";
import styles from "./time.module.css";

const EMPTY = { hours: "", minutes: "", note: "" };

/** A form to add time by hand: the day, hours and minutes, and an optional note. */
export function AddTime({ taskId, onDone }: { taskId: string; onDone: () => void }) {
  const today = localDay(new Date());
  const [day, setDay] = useState(today);
  const [form, setForm] = useState(EMPTY);
  const [problem, setProblem] = useState<string | null>(null);
  const { mutateAsync } = useAddTime(taskId);
  const toast = useToast();
  const { submit, busy, error } = useSubmit((minutes: number) =>
    mutateAsync({ work_date: day, minutes, note: form.note.trim() || undefined }, {
      onSuccess: () => { toast({ title: "Time added", text: formatMinutes(minutes) }); onDone(); },
    }));

  /** Checks the day and the length, then saves. */
  const save = (event: FormEvent) => {
    event.preventDefault();
    const minutes = parseDuration(form.hours, form.minutes);
    const found = !day || day > today ? "Choose today or an earlier day." : minutes ? null : "Enter between 1 minute and 24 hours.";
    setProblem(found);
    if (!found && minutes) void submit(minutes);
  };

  return (
    <form className={styles.add} onSubmit={save} noValidate>
      <Field label="Day"><Input type="date" max={today} value={day} onChange={(event) => setDay(event.target.value)} /></Field>
      <Field label="Hours"><Input inputMode="numeric" maxLength={2} value={form.hours} onChange={(event) => setForm({ ...form, hours: event.target.value })} /></Field>
      <Field label="Minutes"><Input inputMode="numeric" maxLength={4} value={form.minutes} onChange={(event) => setForm({ ...form, minutes: event.target.value })} /></Field>
      <div className={styles.full}>
        <Field label="Note (optional)"><Input maxLength={500} value={form.note} onChange={(event) => setForm({ ...form, note: event.target.value })} /></Field>
      </div>
      <FormError>{problem ?? (error instanceof Error && error.message)}</FormError>
      <div className={styles.actions}>
        <Button onClick={onDone}>Cancel</Button>
        <Button type="submit" variant="primary" loading={busy}>Save time</Button>
      </div>
    </form>
  );
}
