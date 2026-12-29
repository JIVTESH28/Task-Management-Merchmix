import { useCallback } from "react";
import { useSearchParams } from "react-router";
import type { Scope } from "@/api/calendar";
import { localDay } from "@/components/tasks/dates";

const MONTH = /^\d{4}-(0[1-9]|1[0-2])$/;

/** Keeps the shown month and the filters in the address, so that Back, reload and the task panel keep them. */
export function usePlanView() {
  const [params, setParams] = useSearchParams();
  const today = localDay(new Date());
  const asked = params.get("month") ?? "";
  const scope: Scope = { teamId: params.get("team"), boardId: params.get("board"), person: params.get("person") };

  /** Writes values to the address. Null removes one. */
  const change = useCallback((values: Record<string, string | null>) => setParams((current) => {
    for (const [name, value] of Object.entries(values)) {
      if (value === null) current.delete(name);
      else current.set(name, value);
    }
    return current;
  }, { replace: true }), [setParams]);

  return {
    today, scope, params, change,
    month: MONTH.test(asked) ? asked : today.slice(0, 7),
    setMonth: (month: string | null) => change({ month }),
    setScope: ({ teamId, boardId, person }: Scope) => change({ team: teamId, board: boardId, person }),
  };
}
