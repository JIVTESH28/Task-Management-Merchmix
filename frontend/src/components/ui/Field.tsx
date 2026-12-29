import { createContext, useContext, useId, useMemo, type ReactNode } from "react";
import styles from "./Field.module.css";

const FieldContext = createContext<{ id?: string; errorId?: string }>({});

/** Returns the id and error id that the surrounding Field expects its control to use. */
export const useField = () => useContext(FieldContext);

interface Props {
  label: string;
  error?: string | null;
  children: ReactNode;
}

/** Labels one Input, Textarea or Dropdown and shows its error underneath. */
export function Field({ label, error, children }: Props) {
  const id = useId();
  const errorId = error ? `${id}-error` : undefined;
  const context = useMemo(() => ({ id, errorId }), [id, errorId]);
  return (
    <div className={styles.field}>
      <label htmlFor={id}>{label}</label>
      <FieldContext value={context}>{children}</FieldContext>
      {error && <p id={errorId} role="alert" className={styles.error}>{error}</p>}
    </div>
  );
}

/** A form-level error message. Renders nothing without text. */
export function FormError({ children }: { children?: ReactNode }) {
  return children ? <p role="alert" className={styles.error}>{children}</p> : null;
}
