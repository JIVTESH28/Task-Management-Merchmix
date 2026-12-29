import type { ReactNode } from "react";
import { useBoards } from "@/api/boards";
import type { Scope } from "@/api/calendar";
import { usePeople, useTeams } from "@/api/teams";
import { useSession } from "@/app/session";
import { Button, Dropdown, Field } from "@/components/ui";
import styles from "./planning.module.css";

interface Choice { id: string; name: string }
interface PickProps { label: string; all: string; value: string | null; choices: Choice[]; disabled?: boolean; onChange: (value: string | null) => void }

/** A labelled dropdown whose first option means no filter. */
function Pick({ label, all, value, choices, disabled, onChange }: PickProps) {
  const options = [{ value: null, label: all }, ...choices.map(({ id, name }) => ({ value: id, label: name }))];
  return (
    <Field label={label}>
      <Dropdown<string | null> label={label} value={value} options={options} disabled={disabled} onChange={onChange} />
    </Field>
  );
}

/** Says that a filter's list did not load and offers another try. */
const FilterError = ({ onRetry }: { onRetry: () => void }) => (
  <p role="alert" className={styles.filterError}>Some filters did not load. <Button onClick={onRetry}>Try again</Button></p>
);

/** Picks one person, by email. Renders nothing for staff, who only see themselves. */
export function PersonFilter({ value, onChange }: { value: string | null; onChange: (email: string | null) => void }) {
  return useSession().user?.role === "admin" ? <PersonPick value={value} onChange={onChange} /> : null;
}

/** Loads the people and lists them. Only admins may do this. */
function PersonPick({ value, onChange }: { value: string | null; onChange: (email: string | null) => void }) {
  const { data = [], isPending, isError, refetch } = usePeople();
  if (isError && data.length === 0) return <FilterError onRetry={() => void refetch()} />;
  const choices = data.map(({ email, full_name }) => ({ id: email, name: full_name }));
  return <Pick label="Person" all="Everyone" value={value} choices={choices} disabled={isPending} onChange={onChange} />;
}

/** Picks one team by its ID. */
export function TeamFilter({ value, onChange }: { value: string | null; onChange: (id: string | null) => void }) {
  const { data = [], isPending, isError, refetch } = useTeams();
  if (isError && data.length === 0) return <FilterError onRetry={() => void refetch()} />;
  return <Pick label="Team" all="All teams" value={value} choices={data} disabled={isPending} onChange={onChange} />;
}

/** Picks one board by its ID, from one team or from all. */
function BoardFilter({ teamId, value, onChange }: { teamId: string | null; value: string | null; onChange: (id: string | null) => void }) {
  const { data = [], isPending, isError, refetch } = useBoards();
  if (isError && data.length === 0) return <FilterError onRetry={() => void refetch()} />;
  const choices = data
    .filter(({ team_id }) => !teamId || team_id === teamId)
    .map(({ id, name, team_name }) => ({ id, name: teamId ? name : `${name} (${team_name})` }));
  return <Pick label="Board" all="All boards" value={value} choices={choices} disabled={isPending} onChange={onChange} />;
}

interface ScopeFiltersProps { scope: Scope; onChange: (scope: Scope) => void; withPerson?: boolean; children?: ReactNode }

/** The team and board filters, and for admins the person filter. A new team clears the board. */
export function ScopeFilters({ scope, onChange, withPerson = false, children }: ScopeFiltersProps) {
  return (
    <div className={styles.filters}>
      <TeamFilter value={scope.teamId} onChange={(teamId) => onChange({ ...scope, teamId, boardId: null })} />
      <BoardFilter teamId={scope.teamId} value={scope.boardId} onChange={(boardId) => onChange({ ...scope, boardId })} />
      {withPerson && <PersonFilter value={scope.person} onChange={(person) => onChange({ ...scope, person })} />}
      {children}
    </div>
  );
}
