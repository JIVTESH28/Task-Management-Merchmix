import { Icon } from "./ui";
import styles from "./Logo.module.css";

/** The app mark and name. `inverted` suits a dark background. */
export function Logo({ inverted = false }: { inverted?: boolean }) {
  return (
    <div className={`${styles.logo} ${inverted ? styles.inverted : ""}`}>
      <i><Icon name="check" size={14} /></i>
      <span>Taskboard</span>
    </div>
  );
}
