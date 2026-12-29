import { Suspense } from "react";
import { Route, Routes, useLocation } from "react-router";
import { ErrorBoundary, Skeleton, ToastProvider } from "@/components/ui";
import { LoginPage } from "@/features/auth/LoginPage";
import { BoardPage } from "@/features/board/BoardPage";
import { AllTasksPage } from "@/features/tasks/AllTasksPage";
import { MyTasksPage } from "@/features/tasks/MyTasksPage";
import { TaskPanel } from "@/features/tasks/TaskPanel";
import { TaskHistory } from "@/features/history/TaskHistory";
import { TimeTracker } from "@/features/time/TimeTracker";
import { RequireAdmin, RequireUser, StartPage } from "./guards";
import { NotFoundPage } from "./NotFoundPage";
import { AcceptInvitePage, CalendarPage, PerformancePage, ReportsPage, RoadmapPage, TeamsPage } from "./pages";
import { useSession } from "./session";
import { Shell } from "./Shell";

/** Adds the time and history of a task to its panel. */
const taskExtras = (taskId: string) => <><TimeTracker taskId={taskId} /><TaskHistory taskId={taskId} /></>;

/** The task panel route, nested in every page that lists tasks. */
const taskPanel = <Route path="task/:taskId" element={<TaskPanel extras={taskExtras} />} />;

/** All routes. Everything on screen, pop-ups included, starts afresh when the user changes. */
export function App() {
  const { user } = useSession();
  const [, page] = useLocation().pathname.split("/");
  return (
    <ToastProvider key={user?.id ?? "guest"} page={page}>
      <Routes>
        <Route path="/login" element={<LoginPage />} />
        <Route path="/invite" element={<InviteRoute />} />
        <Route element={<RequireUser />}>
          <Route element={<Shell />}>
            <Route index element={<StartPage />} />
            <Route path="/my-tasks" element={<MyTasksPage />}>{taskPanel}</Route>
            <Route path="/boards" element={<BoardPage />} />
            <Route path="/boards/:boardId" element={<BoardPage />}>{taskPanel}</Route>
            <Route path="/calendar" element={<CalendarPage />}>{taskPanel}</Route>
            <Route path="/roadmap" element={<RoadmapPage />}>{taskPanel}</Route>
            <Route path="/performance" element={<PerformancePage />}>{taskPanel}</Route>
            <Route path="/progress" element={<ReportsPage />} />
            <Route element={<RequireAdmin />}>
              <Route path="/tasks" element={<AllTasksPage />}>{taskPanel}</Route>
              <Route path="/teams" element={<TeamsPage />} />
            </Route>
            <Route path="*" element={<NotFoundPage />} />
          </Route>
        </Route>
      </Routes>
    </ToastProvider>
  );
}

/** The public invite page. It stands outside the menu frame, so it has its own fallbacks. */
function InviteRoute() {
  return (
    <ErrorBoundary>
      <Suspense fallback={<Skeleton variant="panel" label="Loading page" />}><AcceptInvitePage /></Suspense>
    </ErrorBoundary>
  );
}
