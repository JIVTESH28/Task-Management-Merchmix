import styles from "./teams.module.css";

interface Choice { value: string; label: string; hint?: string }
interface CheckListProps { legend: string; choices: Choice[]; selected: string[]; onChange: (selected: string[]) => void }

/** Lets the user tick any number of choices. Reports the full list of ticked values. */
export function CheckList({ legend, choices, selected, onChange }: CheckListProps) {
  /** Adds a value when it is missing and removes it when it is present. */
  const toggle = (value: string) =>
    onChange(selected.includes(value) ? selected.filter((item) => item !== value) : [...selected, value]);
  return (
    <fieldset className={styles.checkList}>
      <legend>{legend}</legend>
      <div className={styles.checkListItems}>
        {choices.map(({ value, label, hint }) => (
          <label key={value}>
            <input type="checkbox" checked={selected.includes(value)} onChange={() => toggle(value)} />
            <span>{label}{hint && <small>{hint}</small>}</span>
          </label>
        ))}
      </div>
    </fieldset>
  );
}
