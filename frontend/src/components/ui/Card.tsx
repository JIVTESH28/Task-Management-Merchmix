import type { ComponentProps } from "react";
import styles from "./Card.module.css";

/** A white box with a border and soft shadow. It has no inner padding of its own. */
export function Card({ className = "", ...rest }: ComponentProps<"section">) {
  return <section {...rest} className={`${styles.card} ${className}`} />;
}
