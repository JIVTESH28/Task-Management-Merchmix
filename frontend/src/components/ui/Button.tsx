import type { ComponentProps } from "react";
import styles from "./Button.module.css";

interface Props extends ComponentProps<"button"> {
  variant?: "primary" | "secondary" | "ghost" | "danger";
  loading?: boolean;
}

/** A button in one of four looks. While loading it is disabled and marked busy. */
export function Button({ variant = "secondary", loading = false, disabled, className = "", type = "button", ...rest }: Props) {
  return (
    <button
      {...rest}
      type={type}
      className={`${styles.button} ${styles[variant]} ${className}`}
      disabled={disabled || loading}
      aria-busy={loading || undefined}
    />
  );
}
