import {
  closestCenter, KeyboardCode, KeyboardSensor, MouseSensor, TouchSensor, useSensor, useSensors,
  type CollisionDetection, type DroppableContainer, type KeyboardCoordinateGetter,
} from "@dnd-kit/core";
import type { Status } from "@/api/types";

const COLUMN_PREFIX = "column:";

/** Builds the drop area ID of a column. */
export const columnId = (status: Status) => COLUMN_PREFIX + status;

/** Reads the status from a column's drop area ID. Returns null for a card's ID. */
export const statusOfColumn = (id: string) => (id.startsWith(COLUMN_PREFIX) ? (id.slice(COLUMN_PREFIX.length) as Status) : null);

/** Reads the status that a card or column stored on its drop area. */
const statusOf = (area: DroppableContainer) => area.data.current?.status as Status | undefined;

/** Tells a column's drop area from a card's. */
const isColumn = (area: DroppableContainer) => statusOfColumn(String(area.id)) !== null;

/** Finds the column nearest to the pointer sideways, then the nearest card in it, or the column when it is empty. */
export const findTarget: CollisionDetection = (args) => {
  const { droppableContainers, droppableRects, pointerCoordinates, collisionRect } = args;
  const x = pointerCoordinates?.x ?? collisionRect.left + collisionRect.width / 2;
  /** Measures how far x is outside a column. */
  const distance = (area: DroppableContainer) => {
    const rect = droppableRects.get(area.id);
    return rect ? Math.max(rect.left - x, x - rect.right, 0) : Infinity;
  };
  const columns = droppableContainers.filter(isColumn);
  if (columns.length === 0) return [];
  const column = columns.reduce((best, next) => (distance(next) < distance(best) ? next : best));
  const cards = droppableContainers.filter((area) => !isColumn(area) && statusOf(area) === statusOf(column));
  return cards.length > 0 ? closestCenter({ ...args, droppableContainers: cards }) : [{ id: column.id }];
};

const SIDE_STEPS: Record<string, number> = { [KeyboardCode.Left]: -1, [KeyboardCode.Right]: 1 };
const COLUMN_HEADER = 56;

/** Returns where an arrow key takes the held card: up or down past one card, or across to the next column. */
export const stepWithArrows: KeyboardCoordinateGetter = (event, { context }) => {
  const { active, collisionRect, droppableContainers, droppableRects } = context;
  const status = active?.data.current?.status as Status | undefined;
  if (!status || !collisionRect || !event.code.startsWith("Arrow")) return undefined;
  event.preventDefault();

  /** Lists the places of the cards in a column, from top to bottom. */
  const slots = (column: Status) => droppableContainers.getEnabled()
    .filter((area) => !isColumn(area) && statusOf(area) === column)
    .flatMap((area) => droppableRects.get(area.id) ?? [])
    .sort((a, b) => a.top - b.top);

  const side = SIDE_STEPS[event.code];
  if (side === undefined) {
    const places = slots(status);
    const next = event.code === KeyboardCode.Down
      ? places.find(({ top }) => top > collisionRect.top + 1)
      : places.findLast(({ top }) => top < collisionRect.top - 1);
    return next && { x: next.left, y: next.top };
  }

  const columns = droppableContainers.getEnabled().filter(isColumn)
    .flatMap((area) => ({ status: statusOf(area)!, rect: droppableRects.get(area.id) }))
    .sort((a, b) => (a.rect?.left ?? 0) - (b.rect?.left ?? 0));
  const { status: target, rect: column } = columns[columns.findIndex((other) => other.status === status) + side] ?? {};
  if (!target || !column) return undefined;
  const tops = slots(target).map(({ top }) => top);
  const nearest = tops.sort((a, b) => Math.abs(a - collisionRect.top) - Math.abs(b - collisionRect.top))[0];
  return { x: column.left + (column.width - collisionRect.width) / 2, y: nearest ?? column.top + COLUMN_HEADER };
};

/** Sets up dragging by mouse, by a long press on touch screens, and by keyboard. */
export const useBoardSensors = () => useSensors(
  useSensor(MouseSensor, { activationConstraint: { distance: 6 } }),
  useSensor(TouchSensor, { activationConstraint: { delay: 220, tolerance: 8 } }),
  useSensor(KeyboardSensor, { coordinateGetter: stepWithArrows }),
);
