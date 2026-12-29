import { useId, useRef } from "react";
import { Link } from "react-router";
import { useMarkRead, useNotifications } from "@/api/notifications";
import { Button, Icon, Skeleton, useErrorToast } from "@/components/ui";
import styles from "./NotificationBell.module.css";
import { useArrivals } from "./useArrivals";

/** The bell with the unread count. It opens the list of recent notifications. */
export function NotificationBell() {
  const { data, isError, refetch } = useNotifications();
  const { mutate, isPending } = useMarkRead();
  const showError = useErrorToast();
  const list = useRef<HTMLDivElement>(null);
  const id = useId();
  const unread = data?.unread_count ?? 0;
  useArrivals(data?.notifications);

  /** Marks everything as read and reports a failure. */
  const markRead = () => mutate(undefined, {
    onError: (error) => showError("Notifications were not marked as read", error, markRead),
  });

  return (
    <>
      <button
        type="button" className={styles.bell} popoverTarget={id}
        aria-label={unread ? `Notifications, ${unread} unread` : "Notifications"}
      >
        <Icon name="bell" />
        {unread > 0 && <b aria-hidden="true">{unread > 99 ? "99+" : unread}</b>}
      </button>
      <div ref={list} id={id} popover="auto" className={styles.list} role="region" aria-label="Notifications">
        <header>
          <h2>Notifications</h2>
          {unread > 0 && <Button variant="ghost" loading={isPending} onClick={markRead}>Mark all as read</Button>}
        </header>
        {isError && !data && (
          <p className={styles.mute}>We could not load these. <button type="button" onClick={() => void refetch()}>Try again</button></p>
        )}
        {!isError && !data && <Skeleton variant="list" label="Loading notifications" />}
        {data?.notifications.length === 0 && <p className={styles.mute}>Nothing new.</p>}
        <ul>
          {data?.notifications.map((item) => (
            <li key={item.id} data-unread={!item.read || undefined}>
              <Link to={`/my-tasks/task/${item.task_id}`} onClick={() => list.current?.hidePopover()}>{item.message}</Link>
              <time dateTime={item.created_at}>{formatMoment(item.created_at)}</time>
            </li>
          ))}
        </ul>
      </div>
    </>
  );
}

/** Formats a timestamp as a short local date and time. */
const formatMoment = (timestamp: string) =>
  new Date(timestamp).toLocaleString("en-GB", { day: "numeric", month: "short", hour: "2-digit", minute: "2-digit" });
