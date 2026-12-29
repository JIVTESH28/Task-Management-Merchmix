import { useQueryClient } from "@tanstack/react-query";
import { useEffect, useRef } from "react";
import type { Notification } from "@/api/types";
import { refreshTasks } from "@/api/taskCache";
import { useToast } from "@/components/ui";

/** Shows a pop-up and refreshes the task lists when the list gains notifications after its first load. */
export function useArrivals(notifications: Notification[] | undefined) {
  const client = useQueryClient();
  const toast = useToast();
  const seen = useRef<Set<string> | null>(null);

  useEffect(() => {
    if (!notifications) return;
    const known = seen.current;
    seen.current = new Set([...(known ?? []), ...notifications.map(({ id }) => id)]);
    const fresh = known ? notifications.filter(({ id, read }) => !read && !known.has(id)) : [];
    if (fresh.length === 0) return;
    const news = fresh.length === 1
      ? { title: "New notification", text: fresh[0].message }
      : { title: `${fresh.length} new notifications`, text: "Open the bell to see them." };
    toast({ ...news, acrossPages: true });
    refreshTasks(client);
  }, [notifications, toast, client]);
}
