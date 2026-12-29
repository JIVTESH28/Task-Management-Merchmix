import styles from "./Avatar.module.css";

/** Returns the first letters of the first and last word of a name, in capitals. */
function initials(name: string): string {
  const words = name.trim().split(/\s+/);
  const picked = words.length > 1 ? [words[0], words[words.length - 1]] : words;
  return picked.map((word) => Array.from(word)[0] ?? "").join("").toUpperCase();
}

/** A small circle with a person's initials. The full name shows on hover and is read out. */
export function Avatar({ name }: { name: string }) {
  return <span className={styles.avatar} role="img" aria-label={name} title={name}>{initials(name)}</span>;
}
