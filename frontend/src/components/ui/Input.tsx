import type { ComponentProps } from "react";
import { useField } from "./Field";
import styles from "./Field.module.css";

/** Returns the attributes that tie a control to its surrounding Field. */
function useFieldProps() {
  const { id, errorId } = useField();
  return { id, "aria-describedby": errorId, "aria-invalid": errorId ? true : undefined };
}

/** A single-line text input. Takes every native input prop. */
export function Input({ className = "", ...rest }: ComponentProps<"input">) {
  return <input {...useFieldProps()} {...rest} className={`${styles.control} ${className}`} />;
}

/** A multi-line text input. Takes every native textarea prop. */
export function Textarea({ className = "", ...rest }: ComponentProps<"textarea">) {
  return <textarea rows={3} {...useFieldProps()} {...rest} className={`${styles.control} ${className}`} />;
}
