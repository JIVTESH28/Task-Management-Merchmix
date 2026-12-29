import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useCallback, useMemo, useState } from "react";
import { boardTasksKey, moveTask, type BoardFilter } from "@/api/boards";
import { useStatusBook } from "@/api/statuses";
import { refreshTasks, storeTask } from "@/api/taskCache";
import type { BoardTasks, Task } from "@/api/types";
import { useBlockerWarning } from "@/components/tasks/useBlockerWarning";
import { useErrorToast } from "@/components/ui";
import { applyMove, placeOf, type Move } from "./placement";

const MOVES = ["board-moves"];

/**
 * Adds unsaved moves on top of the server's tasks.
 * Moves are sent one at a time in the order they were made. A failed move simply drops out.
 */
export function useBoardMoves(boardId: string, filter: BoardFilter, tasks: Task[]) {
  const client = useQueryClient();
  const showError = useErrorToast();
  const warnAboutBlockers = useBlockerWarning();
  const { isDone } = useStatusBook();
  const [pending, setPending] = useState<Move[]>([]);
  const { person, priority } = filter;
  const queryKey = useMemo(() => boardTasksKey(boardId, { person, priority }), [boardId, person, priority]);

  const { mutate } = useMutation({
    mutationKey: MOVES,
    scope: { id: MOVES[0] },
    mutationFn: ({ move, key }: { move: Move; key: unknown[] }) => {
      // Neighbours are looked up when the move is sent, because an earlier move may have failed since.
      const base = client.getQueryData<BoardTasks>(key)?.tasks;
      const { status, afterId, beforeId } = (base && placeOf(applyMove(base, move), move.taskId)) ?? move;
      return moveTask(move.taskId, { status, after_id: afterId, before_id: beforeId });
    },
    onSuccess: (task, { move, key }) => {
      const before = client.getQueryData<BoardTasks>(key)?.tasks.find(({ id }) => id === task.id);
      client.setQueryData<BoardTasks>(key, (board) => board && { ...board, tasks: applyMove(board.tasks, move) });
      storeTask(client, task);
      if (isDone(task.status) && !(before && isDone(before.status))) void warnAboutBlockers(move.taskId);
    },
    onError: (error, { move: failed }) => showError("The task was moved back", error, () => move(failed)),
    onSettled: (_task, _error, { move }) => {
      setPending((moves) => moves.filter((other) => other !== move));
      if (client.isMutating({ mutationKey: MOVES }) === 1) refreshTasks(client);
    },
  });

  /** Shows the move at once and queues it for the server. */
  const move = useCallback((next: Move) => {
    void client.cancelQueries({ queryKey });
    setPending((moves) => [...moves, next]);
    mutate({ move: next, key: queryKey });
  }, [client, mutate, queryKey]);

  const shown = useMemo(() => pending.reduce(applyMove, tasks), [pending, tasks]);
  return { tasks: shown, move };
}
