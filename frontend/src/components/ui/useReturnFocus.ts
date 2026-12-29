import { useEffect, useRef } from "react";

/** Gives focus back to whatever had it before the component opened, once the component closes. */
export function useReturnFocus() {
  const opener = useRef<Element | null>(null);
  useEffect(() => {
    opener.current ??= document.activeElement;
    return () => {
      if (opener.current instanceof HTMLElement) opener.current.focus();
    };
  }, []);
}
