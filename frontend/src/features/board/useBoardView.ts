import { useSearchParams } from "react-router";
import type { BoardFilter } from "@/api/boards";
import type { Priority } from "@/api/types";

const PRIORITIES: string[] = ["low", "medium", "high"] satisfies Priority[];

/** Reads the filter and layout from the address, and returns a function that changes one of them. */
export function useBoardView() {
  const [params, setParams] = useSearchParams();
  const priority = params.get("priority");
  const filter: BoardFilter = {
    person: params.get("person"),
    priority: priority && PRIORITIES.includes(priority) ? (priority as Priority) : null,
  };

  /** Sets one value in the address, or removes it when the value is null. */
  const change = (name: "person" | "priority" | "view", value: string | null) => setParams((old) => {
    const next = new URLSearchParams(old);
    if (value) next.set(name, value);
    else next.delete(name);
    return next;
  }, { replace: true });

  return { filter, isTable: params.get("view") === "table", change };
}
