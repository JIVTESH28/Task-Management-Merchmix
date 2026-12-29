import { useCallback, useRef, useState } from "react";
import styles from "./Dropdown.module.css";
import { DropdownMenu } from "./DropdownMenu";
import { useField } from "./Field";
import { Icon } from "./Icon";

export interface Option<T> {
  value: T;
  label: string;
}

interface Props<T> {
  value: T | null;
  options: readonly Option<T>[];
  onChange: (value: T) => void;
  /** Read out by screen readers together with the chosen option. */
  label: string;
  placeholder?: string;
  disabled?: boolean;
  className?: string;
}

/** A single-choice list box. Calls onChange with the picked value, and only when it differs. */
export function Dropdown<T extends string | number | null>(props: Props<T>) {
  const { value, options, onChange, label, placeholder = "Choose", disabled, className = "" } = props;
  const [open, setOpen] = useState(false);
  const trigger = useRef<HTMLButtonElement>(null);
  const openAtPress = useRef(false);
  const field = useField();
  const text = options.find((option) => option.value === value)?.label ?? placeholder;
  const close = useCallback(() => setOpen(false), []);

  /** Closes the menu, returns focus to the trigger and reports a changed value. */
  const pick = (next: T) => {
    close();
    trigger.current?.focus();
    if (next !== value) onChange(next);
  };

  return (
    <>
      <button
        ref={trigger}
        id={field.id}
        type="button"
        className={`${styles.trigger} ${className}`}
        disabled={disabled}
        aria-haspopup="listbox"
        aria-expanded={open}
        aria-label={`${label}: ${text}`}
        aria-describedby={field.errorId}
        onPointerDown={() => { openAtPress.current = open; }}
        onClick={() => {
          setOpen(!openAtPress.current);
          openAtPress.current = false;
        }}
        onKeyDown={(event) => {
          if (event.key !== "ArrowDown" && event.key !== "ArrowUp") return;
          event.preventDefault();
          setOpen(true);
        }}
      >
        <span>{text}</span>
        <Icon name="down" size={16} />
      </button>
      {open && (
        <DropdownMenu trigger={trigger} options={options} value={value} label={label} onPick={pick} onClose={close} />
      )}
    </>
  );
}
