import type { Team } from "@/api/types";
import { Card } from "@/components/ui";
import styles from "./teams.module.css";

interface TeamListProps { teams: Team[]; selectedId: string; onSelect: (id: string) => void }

/** Lists teams with their size and marks the open one. */
export function TeamList({ teams, selectedId, onSelect }: TeamListProps) {
  return (
    <Card>
      <ul className={styles.teamList} aria-label="Teams">
        {teams.map((team) => (
          <li key={team.id}>
            <button type="button" aria-current={team.id === selectedId || undefined} onClick={() => onSelect(team.id)}>
              <strong>{team.name}</strong>
              <small>{team.member_count === 1 ? "1 person" : `${team.member_count} people`}</small>
            </button>
          </li>
        ))}
      </ul>
    </Card>
  );
}
