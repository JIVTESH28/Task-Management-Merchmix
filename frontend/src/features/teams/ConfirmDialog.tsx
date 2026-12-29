import type { ReactNode } from "react";
import { Button, Dialog, FormError } from "@/components/ui";
import styles from "./teams.module.css";

interface ConfirmDialogProps {
  title: string; children: ReactNode; confirmLabel: string; cancelLabel: string;
  loading: boolean; error: Error | null; onConfirm: () => void; onClose: () => void;
}

/** Asks before an action that cannot be undone. Stays open with the message when the action fails. */
export function ConfirmDialog({ title, children, confirmLabel, cancelLabel, loading, error, onConfirm, onClose }: ConfirmDialogProps) {
  return (
    <Dialog open onClose={onClose} title={title}>
      <div className={styles.dialogBody}>
        <p>{children}</p>
        <FormError>{error?.message}</FormError>
        <div className={styles.dialogActions}>
          <Button onClick={onClose}>{cancelLabel}</Button>
          <Button variant="danger" loading={loading} onClick={onConfirm}>{confirmLabel}</Button>
        </div>
      </div>
    </Dialog>
  );
}
