import { Suspense } from "react";
import { Route, Routes } from "react-router";
import { ErrorBoundary, LoadingState, ToastProvider } from "@/components/ui";
import { LoginPage } from "@/features/auth/LoginPage";
import { BoardPage } from "@/features/board/BoardPage";
import { AllTasksPage } from "@/features/tasks/AllTasksPage";
import { MyTasksPage } from "@/features/tasks/MyTasksPage";
import { TaskPanel } from "@/features/tasks/TaskPanel";
import { RequireAdmin, RequireUser, StartPage } from "./guards";
import { lazyPage } from "./lazyPage";
import { NotFoundPage } from "./NotFoundPage";
import { useSession } from "./session";
import { Shell } from "./Shell";

const ReportsPage = lazyPage(() => import("@/features/reports/ReportsPage"));
const TeamsPage = lazyPage(() => import("@/features/teams/TeamsPage"));
const AcceptInvitePage = lazyPage(() => import("@/features/invites/AcceptInvitePage"));

/** The task panel route, nested in every page that lists tasks. */
const taskPanel = <Route path="task/:taskId" element={<TaskPanel />} />;

/** All routes. Everything on screen, pop-ups included, starts afresh when the user changes. */
export function App() {
  const { user } = useSession();
  return (
    <ToastProvider key={user?.id ?? "guest"}>
      <Routes>
        <Route path="/login" element={<LoginPage />} />
        <Route path="/invite" element={<InviteRoute />} />
        <Route element={<RequireUser />}>
          <Route element={<Shell />}>
            <Route index element={<StartPage />} />
            <Route path="/my-tasks" element={<MyTasksPage />}>{taskPanel}</Route>
            <Route path="/boards" element={<BoardPage />} />
            <Route path="/boards/:boardId" element={<BoardPage />}>{taskPanel}</Route>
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
      <Suspense fallback={<LoadingState label="Loading page" />}><AcceptInvitePage /></Suspense>
    </ErrorBoundary>
  );
}
