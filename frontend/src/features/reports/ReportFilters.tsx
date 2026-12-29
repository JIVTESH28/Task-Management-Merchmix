import { useBoards } from "@/api/boards";
import type { ProgressFilter } from "@/api/reports";
import { useTeams } from "@/api/teams";
import { Button, Dropdown, Field } from "@/components/ui";
import { boardsOfTeam } from "./reportData";
import styles from "./reports.module.css";

interface ReportFiltersProps { filter: ProgressFilter; onChange: (filter: ProgressFilter) => void }

/** Lets the user pick a team and one of its boards. Changing the team clears the board. */
export function ReportFilters({ filter, onChange }: ReportFiltersProps) {
  const teams = useTeams();
  const boards = useBoards();
  if ((teams.isError && !teams.data) || (boards.isError && !boards.data)) {
    return (
      <div className={styles.filters} role="alert">
        <span>The team and board filters did not load.</span>
        <Button onClick={() => { void teams.refetch(); void boards.refetch(); }}>Try again</Button>
      </div>
    );
  }
  const teamOptions = (teams.data ?? []).map((team) => ({ value: team.id, label: team.name }));
  const boardOptions = boardsOfTeam(boards.data ?? [], filter.teamId).map((board) => ({
    value: board.id, label: filter.teamId ? board.name : `${board.name} (${board.team_name})`,
  }));
  return (
    <div className={styles.filters}>
      <Field label="Team">
        <Dropdown
          label="Team" value={filter.teamId ?? ""} disabled={teams.isPending}
          options={[{ value: "", label: "All teams" }, ...teamOptions]}
          onChange={(teamId) => onChange({ teamId: teamId || null, boardId: null })}
        />
      </Field>
      <Field label="Board">
        <Dropdown
          label="Board" value={filter.boardId ?? ""} disabled={boards.isPending}
          options={[{ value: "", label: "All boards" }, ...boardOptions]}
          onChange={(boardId) => onChange({ ...filter, boardId: boardId || null })}
        />
      </Field>
    </div>
  );
}
