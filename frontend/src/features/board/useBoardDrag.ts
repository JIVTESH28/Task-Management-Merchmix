import type { DragEndEvent, DragOverEvent, DragStartEvent } from "@dnd-kit/core";
import { useEffect, useState } from "react";
import type { Task } from "@/api/types";
import { statusOfColumn } from "./dragSetup";
import { dropOn, enterColumn, placeOf, samePlace, type Move } from "./placement";

/** Applies "the dragged card is over this target" to the list. A new column is entered at the nearest place. */
function hover(tasks: Task[], { active, over }: Pick<DragOverEvent, "active" | "over">): Task[] {
  if (!over) return tasks;
  const overId = String(over.id);
  const column = statusOfColumn(overId);
  const status = column ?? tasks.find(({ id }) => id === overId)?.status;
  if (!status) return tasks;
  const box = active.rect.current.translated;
  const below = !!box && box.top + box.height / 2 > over.rect.top + over.rect.height / 2;
  return enterColumn(tasks, String(active.id), status, column ? null : overId, below);
}

/** Tracks one drag. Returns the list to draw, the held task, and the handlers for DndContext. */
export function useBoardDrag(tasks: Task[], onMove: (move: Move) => void) {
  const [heldId, setHeldId] = useState<string | null>(null);
  const [preview, setPreview] = useState<Task[] | null>(null);
  const shown = preview ?? tasks;

  // The drag library keeps its listeners when the board closes during a drag. A resize makes it cancel and remove them.
  useEffect(() => () => { window.dispatchEvent(new Event("resize")); }, []);

  /** Forgets the drag and shows the real list again. */
  const reset = () => {
    setHeldId(null);
    setPreview(null);
  };

  const handlers = {
    /** Freezes the list so a refetch cannot move cards under the pointer. */
    onDragStart: ({ active }: DragStartEvent) => {
      setHeldId(String(active.id));
      setPreview(tasks);
    },
    /** Previews the card in the column it is over. */
    onDragOver: (event: DragOverEvent) => setPreview((current) => current && hover(current, event)),
    /** Reports the final place when it differs from the first one. */
    onDragEnd: (event: DragEndEvent) => {
      const { active, over } = event;
      reset();
      if (!over) return;
      const move = placeOf(dropOn(hover(shown, event), String(active.id), String(over.id)), String(active.id));
      if (move && !samePlace(move, placeOf(tasks, move.taskId))) onMove(move);
    },
    onDragCancel: reset,
  };
  return { shown, held: shown.find(({ id }) => id === heldId) ?? null, handlers };
}
