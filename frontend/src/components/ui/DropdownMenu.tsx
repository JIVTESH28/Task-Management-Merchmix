import { useLayoutEffect, useRef, type KeyboardEvent, type RefObject } from "react";
import type { Option } from "./Dropdown";
import styles from "./Dropdown.module.css";
import { Icon } from "./Icon";

const EDGE = 8;
const GAP = 6;

/** Places the menu under its trigger, or above it when there is more room there, inside the screen. */
function place(menu: HTMLElement, trigger: HTMLElement) {
  const box = trigger.getBoundingClientRect();
  const below = innerHeight - box.bottom - GAP - EDGE;
  const above = box.top - GAP - EDGE;
  menu.style.minWidth = `${Math.max(box.width, 160)}px`;
  menu.style.maxHeight = `${Math.max(below, above, 120)}px`;
  const { offsetWidth: width, offsetHeight: height } = menu;
  const top = height <= below || below >= above ? box.bottom + GAP : box.top - GAP - height;
  menu.style.left = `${Math.max(EDGE, Math.min(box.left, innerWidth - width - EDGE))}px`;
  menu.style.top = `${Math.max(EDGE, Math.min(top, innerHeight - height - EDGE))}px`;
}

/** Returns the index to focus after a key press, or null when the key does not move focus. */
function nextIndex(key: string, current: number, labels: string[]): number | null {
  const count = labels.length;
  if (key === "ArrowDown") return (current + 1) % count;
  if (key === "ArrowUp") return (current - 1 + count) % count;
  if (key === "Home") return 0;
  if (key === "End") return count - 1;
  if (key.length !== 1 || key === " ") return null;
  const order = labels.map((_, step) => (current + 1 + step) % count);
  return order.find((index) => labels[index].toLowerCase().startsWith(key.toLowerCase())) ?? null;
}

interface Props<T> {
  trigger: RefObject<HTMLButtonElement | null>;
  options: readonly Option<T>[];
  value: T | null;
  label: string;
  onPick: (value: T) => void;
  onClose: () => void;
}

/** The open list of a Dropdown. It uses the browser's top layer, so no parent can clip it. */
export function DropdownMenu<T extends string | number | null>({ trigger, options, value, label, onPick, onClose }: Props<T>) {
  const menu = useRef<HTMLDivElement>(null);

  useLayoutEffect(() => {
    const element = menu.current!;
    const button = trigger.current!;
    if (!element.matches(":popover-open")) element.showPopover();
    /** Follows the trigger, unless the menu itself is what scrolled. */
    const reposition = (event?: Event) => {
      if (event?.target !== element) place(element, button);
    };
    reposition();
    (element.querySelector<HTMLElement>("[aria-selected=true]") ?? element.querySelector<HTMLElement>("button"))?.focus();
    document.addEventListener("scroll", reposition, true);
    window.addEventListener("resize", reposition);
    return () => {
      document.removeEventListener("scroll", reposition, true);
      window.removeEventListener("resize", reposition);
    };
  }, [trigger]);

  /** Moves focus with the keyboard and closes on Tab or Escape. */
  const onKeyDown = (event: KeyboardEvent) => {
    event.stopPropagation();
    if (event.key === "Tab" || event.key === "Escape") {
      event.preventDefault();
      onClose();
      trigger.current?.focus();
      return;
    }
    const items = [...menu.current!.querySelectorAll("button")];
    const index = nextIndex(event.key, items.indexOf(document.activeElement as HTMLButtonElement), options.map((o) => o.label));
    if (index === null) return;
    event.preventDefault();
    items[index]?.focus();
  };

  return (
    <div
      ref={menu} popover="auto" role="listbox" aria-label={label} className={styles.menu}
      onKeyDown={onKeyDown} onToggle={(event) => { if (event.newState === "closed") onClose(); }}
    >
      {options.map((option) => (
        <button
          key={String(option.value)} type="button" role="option" tabIndex={-1}
          aria-selected={option.value === value} onClick={() => onPick(option.value)}
        >
          <span>{option.label}</span>
          {option.value === value && <Icon name="check" size={16} />}
        </button>
      ))}
      {options.length === 0 && <p className={styles.none}>Nothing to choose</p>}
    </div>
  );
}
