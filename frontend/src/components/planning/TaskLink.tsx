import type { ComponentProps } from "react";
import { Link, useLocation } from "react-router";

/** Opens a task in the side panel of the current page and keeps the page's filters. */
export function TaskLink({ taskId, ...rest }: { taskId: string } & Omit<ComponentProps<typeof Link>, "to">) {
  const { search } = useLocation();
  return <Link {...rest} to={{ pathname: `task/${taskId}`, search }} />;
}
