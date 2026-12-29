import { keepPreviousData, useQuery } from "@tanstack/react-query";
import { queryString } from "./calendar";
import { request } from "./client";
import { TASKS } from "./taskCache";
import { requireLists } from "./teams";
import type { Accomplishments, Burndown, Performance } from "./types";

export const ACCOMPLISHMENTS_PER_PAGE = 20;

/** A period with both days included, and optionally one team and one person. */
export interface ReportScope { from: string; to: string; teamId: string | null; person: string | null }

/** Turns a scope into the API's parameter names. */
const parameters = ({ from, to, teamId, person }: ReportScope) => ({ from, to, team_id: teamId, assignee_email: person });

/** Loads the results of each team and person. Keeps the old ones on screen while new ones load. */
export const usePerformance = ({ from, to, teamId }: Omit<ReportScope, "person">) => useQuery({
  queryKey: [...TASKS, "performance", from, to, teamId],
  queryFn: ({ signal }) => request<Performance>("GET", `/reports/performance${queryString({ from, to, team_id: teamId })}`, undefined, signal)
    .then((data) => requireLists(data, "teams", "people")),
  placeholderData: keepPreviousData,
});

/** Loads the open tasks at the end of each day of a period. */
export const useBurndown = (scope: ReportScope) => useQuery({
  queryKey: [...TASKS, "burndown", parameters(scope)],
  queryFn: ({ signal }) => request<Burndown>("GET", `/reports/burndown${queryString(parameters(scope))}`, undefined, signal)
    .then((data) => requireLists(data, "days")),
  placeholderData: keepPreviousData,
});

/** Loads one page of finished tasks, counted from 0, newest first. */
export const useAccomplishments = (scope: ReportScope, page: number) => useQuery({
  queryKey: [...TASKS, "accomplishments", parameters(scope), page],
  queryFn: ({ signal }) => {
    const paging = { limit: ACCOMPLISHMENTS_PER_PAGE, offset: page * ACCOMPLISHMENTS_PER_PAGE };
    return request<Accomplishments>("GET", `/reports/accomplishments${queryString({ ...parameters(scope), ...paging })}`, undefined, signal)
      .then((data) => requireLists(data, "items"));
  },
  placeholderData: keepPreviousData,
});
