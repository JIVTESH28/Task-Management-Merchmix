import { useState } from "react";
import type { Span } from "@/components/planning/days";
import { Dropdown, Field, Input } from "@/components/ui";
import { lastDays, periodError } from "./period";

const CHOICES = [
  { value: "7", label: "Last 7 days" }, { value: "30", label: "Last 30 days" }, { value: "90", label: "Last 90 days" }, { value: "own", label: "Own dates" },
];

interface PeriodPickerProps { period: Span; today: string; onChange: (period: Span) => void }

/** Picks a period: the last 7, 30 or 90 days, or two dates. Passes on only periods the server accepts. */
export function PeriodPicker({ period, today, onChange }: PeriodPickerProps) {
  const [choice, setChoice] = useState("30");
  const [draft, setDraft] = useState(period);
  const error = periodError(draft);

  /** Uses a fixed period at once, or opens the two dates with the current period in them. */
  const choose = (value: string) => {
    setChoice(value);
    setDraft(period);
    if (value !== "own") onChange(lastDays(Number(value), today));
  };

  /** Keeps what was typed and passes it on when it is a valid period. */
  const edit = (next: Span) => {
    setDraft(next);
    if (!periodError(next)) onChange(next);
  };

  return (
    <>
      <Field label="Period"><Dropdown label="Period" value={choice} options={CHOICES} onChange={choose} /></Field>
      {choice === "own" && (
        <>
          <Field label="From"><Input type="date" value={draft.from} onChange={(event) => edit({ ...draft, from: event.target.value })} /></Field>
          <Field label="To" error={error}><Input type="date" value={draft.to} onChange={(event) => edit({ ...draft, to: event.target.value })} /></Field>
        </>
      )}
    </>
  );
}
