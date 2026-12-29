import type { ReactNode } from "react";
import styles from "./PageHeader.module.css";

interface Props {
  title: string;
  subtitle?: ReactNode;
  actions?: ReactNode;
}

/** The page title with a line under it and buttons on the right. */
export function PageHeader({ title, subtitle, actions }: Props) {
  return (
    <header className={styles.header}>
      <title>{`${title} · Taskboard`}</title>
      <div>
        <h1>{title}</h1>
        {subtitle && <p>{subtitle}</p>}
      </div>
      {actions && <div className={styles.actions}>{actions}</div>}
    </header>
  );
}
