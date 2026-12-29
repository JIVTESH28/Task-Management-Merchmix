import { usePeople } from "@/api/teams";
import type { Board, Priority } from "@/api/types";
import { Dropdown, PRIORITY_OPTIONS } from "@/components/ui";
import styles from "./BoardToolbar.module.css";
import type { useBoardView } from "./useBoardView";

interface Props {
  boards: Board[];
  boardId: string;
  onBoard: (id: string) => void;
  isAdmin: boolean;
  view: ReturnType<typeof useBoardView>;
}

const ANY_PRIORITY = [{ value: null, label: "Any priority" }, ...PRIORITY_OPTIONS];

/** The board picker, the filters and the switch between kanban and table. */
export function BoardToolbar({ boards, boardId, onBoard, isAdmin, view }: Props) {
  const { filter, isTable, change } = view;
  const options = boards.map(({ id, name, team_name }) => ({ value: id, label: `${name} · ${team_name}` }));
  return (
    <div className={styles.toolbar}>
      <div className={styles.board}><Dropdown label="Board" value={boardId} options={options} onChange={onBoard} /></div>
      {isAdmin && <PersonFilter value={filter.person} onChange={(email) => change("person", email)} />}
      <div className={styles.filter}>
        <Dropdown<Priority | null> label="Priority" value={filter.priority} options={ANY_PRIORITY} onChange={(value) => change("priority", value)} />
      </div>
      <div className={styles.switch} role="group" aria-label="Layout">
        <button type="button" aria-pressed={!isTable} onClick={() => change("view", null)}>Kanban</button>
        <button type="button" aria-pressed={isTable} onClick={() => change("view", "table")}>Table</button>
      </div>
    </div>
  );
}

/** Narrows the board to one person. Only admins may load the list of people. */
function PersonFilter({ value, onChange }: { value: string | null; onChange: (email: string | null) => void }) {
  const { data: people = [] } = usePeople();
  const options = [{ value: null, label: "Everyone" }, ...people.map(({ email, full_name }) => ({ value: email, label: full_name }))];
  return <div className={styles.filter}><Dropdown<string | null> label="Person" value={value} options={options} onChange={onChange} /></div>;
}
