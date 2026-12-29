import { Button } from "@/components/ui";
import styles from "./AllTasksPage.module.css";

/** Previous and Next buttons. Pages count from 0. Renders nothing for a single page. */
export function Pager({ page, pages, onChange }: { page: number; pages: number; onChange: (page: number) => void }) {
  if (pages <= 1) return null;
  return (
    <nav className={styles.pager} aria-label="Pages">
      <span>Page {page + 1} of {pages}</span>
      <Button disabled={page === 0} onClick={() => onChange(page - 1)}>Previous</Button>
      <Button disabled={page >= pages - 1} onClick={() => onChange(page + 1)}>Next</Button>
    </nav>
  );
}
