import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { request } from "./client";
import type { NotificationList } from "./types";

const NOTIFICATIONS = ["notifications"];
const POLL_MS = 30_000;

/** Loads the newest notifications every 30 seconds. Polling waits while the tab is hidden. */
export const useNotifications = () => useQuery({
  queryKey: NOTIFICATIONS,
  queryFn: ({ signal }) => request<NotificationList>("GET", "/notifications", undefined, signal),
  refetchInterval: POLL_MS,
  refetchIntervalInBackground: false,
});

/** Marks all of the user's notifications as read. */
export function useMarkRead() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: () => request<void>("POST", "/notifications/read"),
    onSuccess: () => client.setQueryData(NOTIFICATIONS, (list: NotificationList | undefined) =>
      list && { unread_count: 0, notifications: list.notifications.map((item) => ({ ...item, read: true })) }),
  });
}
