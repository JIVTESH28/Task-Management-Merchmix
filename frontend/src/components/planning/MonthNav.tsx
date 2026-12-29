import { Button } from "@/components/ui";
import { addMonths } from "./days";
import styles from "./planning.module.css";

interface MonthNavProps { label: string; month: string; step?: number; onChange: (month: string | null) => void }

/** Previous, Today and Next buttons with the shown period between them. Null means the current month. */
export function MonthNav({ label, month, step = 1, onChange }: MonthNavProps) {
  return (
    <div className={styles.nav}>
      <h2 aria-live="polite">{label}</h2>
      <Button onClick={() => onChange(addMonths(month, -step))}>Previous</Button>
      <Button onClick={() => onChange(null)}>Today</Button>
      <Button onClick={() => onChange(addMonths(month, step))}>Next</Button>
    </div>
  );
}
