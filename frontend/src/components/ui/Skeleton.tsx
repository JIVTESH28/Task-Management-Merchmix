import type { ReactNode } from "react";
import { Card } from "./Card";
import styles from "./Skeleton.module.css";

/** One grey block. Sizes are CSS lengths. */
const Block = ({ width = "100%", height = "14px" }: { width?: string; height?: string }) => <i style={{ width, height }} />;

/** Repeats a shape a number of times. */
const times = (count: number, shape: (index: number) => ReactNode) => Array.from({ length: count }, (_, index) => shape(index));

/** A label with a control under it. */
const Field = ({ height = "44px" }: { height?: string }) => <div className={styles.field}><Block width="80px" /><Block height={height} /></div>;

const SHAPES = {
  table: () => (
    <Card>
      <div className={styles.head}><Block width="60px" /></div>
      {times(6, (row) => (
        <div key={row} className={styles.row}><Block width="45%" /><Block width="64px" height="24px" /><Block width="150px" height="44px" /></div>
      ))}
    </Card>
  ),
  board: () => (
    <div className={styles.board}>
      {times(4, (column) => (
        <div key={column} className={styles.column}>
          <Block width="90px" />
          {times(3 - (column % 3), (card) => (
            <div key={card} className={styles.card}><Block width="80%" /><Block width="64px" height="24px" /><Block width="150px" height="36px" /></div>
          ))}
        </div>
      ))}
    </div>
  ),
  panel: () => (
    <div className={styles.panel}>
      <div className={styles.pair}><Field /><Field /></div>
      <Field /><Field height="116px" /><Field />
      <div className={styles.pair}><Field /><Field /></div>
    </div>
  ),
  cards: () => (
    <div className={styles.cards}>
      {times(4, (card) => <Card key={card} className={styles.stat}><Block width="50%" /><Block width="40%" height="30px" /></Card>)}
    </div>
  ),
  chart: () => <Card className={styles.chart}><Block width="140px" height="18px" /><Block height="240px" /></Card>,
  list: () => <div className={styles.list}>{times(3, (row) => <div key={row}><Block width="90%" /><Block width="35%" height="12px" /></div>)}</div>,
};

/** Grey shapes in the size of the content that is loading. They appear only after a short wait. */
export function Skeleton({ variant, label = "Loading" }: { variant: keyof typeof SHAPES; label?: string }) {
  return <div role="status" aria-busy="true" aria-label={label} className={styles.skeleton}>{SHAPES[variant]()}</div>;
}

/** Dims its content while `when` is true, for old data that is about to be replaced. */
export function Dimmed({ when, children }: { when: boolean; children: ReactNode }) {
  return <div className={styles.dimmable} aria-busy={when} data-dimmed={when || undefined}>{children}</div>;
}
