import { Fragment, useEffect, useRef, type KeyboardEvent, type ReactNode } from "react";
import { useLocation, useNavigate, useParams } from "react-router";
import { useTaskDetail } from "@/api/tasks";
import { ErrorState, Icon, Skeleton, useReturnFocus } from "@/components/ui";
import { DeleteTask } from "./DeleteTask";
import { TaskContent } from "./TaskContent";
import styles from "./TaskPanel.module.css";

/** The side panel for the task in the address. Closing it returns to the page underneath. `extras` adds more parts below. */
export function TaskPanel({ extras }: { extras?: (taskId: string) => ReactNode }) {
  const { taskId = "" } = useParams();
  const { search } = useLocation();
  const navigate = useNavigate();
  const { data, error, refetch } = useTaskDetail(taskId);
  /** Goes back to the page underneath with its filters. */
  const close = () => void navigate({ pathname: "..", search });

  return (
    <Panel taskId={taskId} onClose={close} actions={data && <DeleteTask task={data.task} onDeleted={close} />}>
      {error && !data && <ErrorState error={error} onRetry={() => void refetch()} />}
      {!error && !data && <Skeleton variant="panel" label="Loading task" />}
      {data && <TaskContent key={taskId} detail={data} />}
      {data && extras && <Fragment key={`extras ${taskId}`}>{extras(taskId)}</Fragment>}
    </Panel>
  );
}

interface PanelProps {
  taskId: string;
  onClose: () => void;
  actions?: ReactNode;
  children: ReactNode;
}

/** The panel frame. It takes focus when it opens or shows another task, and closes on Escape. */
function Panel({ taskId, onClose, actions, children }: PanelProps) {
  const closeButton = useRef<HTMLButtonElement>(null);
  useReturnFocus();
  useEffect(() => closeButton.current?.focus(), [taskId]);

  /** Closes on Escape, unless a dialog inside the panel is open and takes the key itself. */
  const onKeyDown = (event: KeyboardEvent<HTMLElement>) => {
    if (event.key === "Escape" && !(event.target as Element).closest("dialog")) onClose();
  };

  return (
    <aside className={styles.panel} aria-label="Task details" onKeyDown={onKeyDown}>
      <header className={styles.bar}>
        <button ref={closeButton} type="button" className={styles.close} aria-label="Close task details" onClick={onClose}>
          <Icon name="close" />
        </button>
        {actions}
      </header>
      <div className={styles.content}>{children}</div>
    </aside>
  );
}
