import type { ReactNode } from "react";
import type { Role } from "@/api/types";
import { Avatar, Card } from "@/components/ui";
import styles from "./teams.module.css";

interface PersonRowProps { name: string; detail: string; role: Role; children: ReactNode }

/** Frames a list of PersonRow items. */
export function PersonList({ children }: { children: ReactNode }) {
  return <Card><ul className={styles.personList}>{children}</ul></Card>;
}

/** Shows one person with a detail line, their role and an action. */
export function PersonRow({ name, detail, role, children }: PersonRowProps) {
  return (
    <li>
      <Avatar name={name} />
      <div className={styles.personName}><strong>{name}</strong><small>{detail}</small></div>
      <span className={styles.role}>{role === "admin" ? "Admin" : "Staff"}</span>
      {children}
    </li>
  );
}
