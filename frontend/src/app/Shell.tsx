import { useQueryClient } from "@tanstack/react-query";
import { Suspense } from "react";
import { NavLink, Outlet, useLocation } from "react-router";
import type { User } from "@/api/types";
import { Logo } from "@/components/Logo";
import { Button, ErrorBoundary, Icon, Skeleton, useSubmit, type IconName } from "@/components/ui";
import { NotificationBell } from "@/features/notifications/NotificationBell";
import { RunningTimer } from "@/features/time/RunningTimer";
import { preloadPage } from "./pages";
import { useSession } from "./session";
import styles from "./Shell.module.css";

const MENU: { to: string; label: string; icon: IconName; adminOnly?: boolean }[] = [
  { to: "/my-tasks", label: "My tasks", icon: "check" },
  { to: "/tasks", label: "All tasks", icon: "list", adminOnly: true },
  { to: "/boards", label: "Board", icon: "board" },
  { to: "/calendar", label: "Calendar", icon: "calendar" },
  { to: "/roadmap", label: "Roadmap", icon: "roadmap" },
  { to: "/progress", label: "Progress", icon: "chart" },
  { to: "/performance", label: "Performance", icon: "gauge" },
  { to: "/teams", label: "Teams", icon: "people", adminOnly: true },
];

/** The page frame: menu on the left, bell at the top right, and the open page. */
export function Shell() {
  const { user, signOut } = useSession();
  const { pathname } = useLocation();
  const { submit: leave, busy } = useSubmit(signOut);
  if (!user) return null;
  return (
    <div className={styles.shell}>
      <aside className={styles.side}>
        <div className={styles.logo}><Logo /></div>
        <Menu role={user.role} />
        <div className={styles.who}>
          <p><strong>{user.full_name}</strong><span>{user.role === "admin" ? "Admin" : "Staff"}</span></p>
          <Button variant="ghost" loading={busy} onClick={() => void leave()}><Icon name="exit" />Sign out</Button>
        </div>
      </aside>
      <div className={styles.main}>
        <div className={styles.top}><NotificationBell /></div>
        <RunningTimer />
        <main className={styles.page}>
          <ErrorBoundary resetKey={pathname}>
            <Suspense fallback={<Skeleton variant="cards" label="Loading page" />}><Outlet /></Suspense>
          </ErrorBoundary>
        </main>
      </div>
    </div>
  );
}

/** Links to the pages the role may open. */
function Menu({ role }: { role: User["role"] }) {
  const client = useQueryClient();
  return (
    <nav className={styles.menu} aria-label="Main">
      {MENU.filter(({ adminOnly }) => !adminOnly || role === "admin").map(({ to, label, icon }) => (
        <NavLink key={to} to={to} onPointerEnter={() => preloadPage(to, client)} onFocus={() => preloadPage(to, client)}><Icon name={icon} /><span>{label}</span></NavLink>
      ))}
    </nav>
  );
}
