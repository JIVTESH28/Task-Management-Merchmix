import type { QueryClient } from "@tanstack/react-query";
import { boardList } from "@/api/boards";
import { taskPage } from "@/api/tasks";
import { lazyPage } from "./lazyPage";

export const ReportsPage = lazyPage(() => import("@/features/reports/ReportsPage"));
export const CalendarPage = lazyPage(() => import("@/features/calendar/CalendarPage"));
export const RoadmapPage = lazyPage(() => import("@/features/roadmap/RoadmapPage"));
export const PerformancePage = lazyPage(() => import("@/features/reports/PerformancePage"));
export const TeamsPage = lazyPage(() => import("@/features/teams/TeamsPage"));
export const AcceptInvitePage = lazyPage(() => import("@/features/invites/AcceptInvitePage"));

// My tasks is missing on purpose: an extra read would turn its "database" label into "cache" before the person asks.
const PRELOAD: Record<string, (client: QueryClient) => void> = {
  "/tasks": (client) => void client.prefetchQuery(taskPage(0)),
  "/boards": (client) => void client.prefetchQuery(boardList),
  "/calendar": CalendarPage.preload,
  "/roadmap": RoadmapPage.preload,
  "/progress": ReportsPage.preload,
  "/performance": PerformancePage.preload,
  "/teams": TeamsPage.preload,
};

/** Loads a page's code or first data before it is opened. */
export const preloadPage = (path: string, client: QueryClient) => PRELOAD[path]?.(client);
