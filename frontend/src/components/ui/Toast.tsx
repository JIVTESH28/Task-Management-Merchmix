import { createContext, useCallback, useContext, useEffect, useRef, useState, type ReactNode } from "react";
import styles from "./Toast.module.css";

export interface ToastOptions {
  title: string;
  text?: string;
  kind?: "info" | "error";
  /** Stays until the reader closes it. */
  keep?: boolean;
  /** Stays when another page opens, for news that is not about the page. */
  acrossPages?: boolean;
  /** An extra button. Pressing it also closes the pop-up. */
  action?: { label: string; onClick: () => void };
}

type Item = ToastOptions & { id: number };

const SHOW_MS = { info: 4000, error: 10000 };

const ToastContext = createContext<(options: ToastOptions) => void>(() => {});

/** Returns the function that shows a pop-up: `const toast = useToast(); toast({ title })`. */
export const useToast = () => useContext(ToastContext);

/**
 * Holds the pop-ups and shows them at the bottom right: at most the newest message and the newest error.
 * A new `page` value clears those that belong to the page before.
 */
export function ToastProvider({ page = "", children }: { page?: string; children: ReactNode }) {
  const [items, setItems] = useState<Item[]>([]);
  const [shownPage, setShownPage] = useState(page);
  if (page !== shownPage) {
    setShownPage(page);
    setItems((current) => current.filter(({ acrossPages }) => acrossPages));
  }
  const nextId = useRef(0);
  const toast = useCallback((options: ToastOptions) => {
    const id = nextId.current++;
    setItems((current) => [...current.filter(({ kind = "info" }) => kind !== (options.kind ?? "info")), { ...options, id }]);
  }, []);
  const close = useCallback((id: number) => setItems((current) => current.filter((item) => item.id !== id)), []);

  return (
    <ToastContext value={toast}>
      {children}
      <div className={styles.stack} role="status" aria-live="polite">
        {items.map((item) => <Toast key={item.id} item={item} onClose={close} />)}
      </div>
    </ToastContext>
  );
}

/** One pop-up. It closes by itself, but waits while the pointer or focus is on it. */
function Toast({ item, onClose }: { item: Item; onClose: (id: number) => void }) {
  const [held, setHeld] = useState(false);
  const { id, keep, kind = "info", title, text, action } = item;

  useEffect(() => {
    if (keep || held) return;
    const timer = setTimeout(() => onClose(id), SHOW_MS[kind]);
    return () => clearTimeout(timer);
  }, [id, keep, held, kind, onClose]);

  /** Closes the pop-up, then runs its action. */
  const act = () => {
    onClose(id);
    action?.onClick();
  };

  return (
    <div
      className={styles.toast} data-kind={kind}
      onPointerEnter={() => setHeld(true)} onPointerLeave={() => setHeld(false)}
      onFocus={() => setHeld(true)} onBlur={() => setHeld(false)}
    >
      <div>
        <strong>{title}</strong>
        {text && <p>{text}</p>}
        {action && <button type="button" className={styles.action} onClick={act}>{action.label}</button>}
      </div>
      <button type="button" onClick={() => onClose(id)}>Close</button>
    </div>
  );
}
