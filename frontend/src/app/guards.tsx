import { Navigate, Outlet, useLocation } from "react-router";
import { EmptyState } from "@/components/ui";
import { useSession } from "./session";

/** Lets signed-in users through. Others go to the login page, which can bring them back here. */
export function RequireUser() {
  const { user, exit } = useSession();
  const { pathname, search } = useLocation();
  if (user) return <Outlet />;
  return <Navigate to="/login" replace state={exit.startsWith("signed_out") ? null : { from: pathname + search }} />;
}

/** Lets admins through and tells others why the page is closed to them. */
export function RequireAdmin() {
  const { user } = useSession();
  if (user?.role === "admin") return <Outlet />;
  return <EmptyState title="Only admins can open this page" text="Ask an admin if you need something from it." />;
}

/** Sends each role to its own first page. */
export function StartPage() {
  const { user } = useSession();
  return <Navigate to={user?.role === "admin" ? "/tasks" : "/my-tasks"} replace />;
}
