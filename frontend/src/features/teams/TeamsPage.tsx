import { useState } from "react";
import { useTeams } from "@/api/teams";
import type { Team } from "@/api/types";
import { Button, EmptyState, ErrorState, PageHeader, Skeleton } from "@/components/ui";
import { CreateTeamDialog } from "./CreateTeamDialog";
import { InviteDialog } from "./InviteDialog";
import { PendingInvites } from "./PendingInvites";
import { TeamList } from "./TeamList";
import { TeamMembers } from "./TeamMembers";
import styles from "./teams.module.css";

interface TeamBrowserProps { teams: Team[]; selectedId: string | null; onSelect: (id: string) => void }

/** Shows the team list beside the open team. Opens the first team when none is chosen. */
function TeamBrowser({ teams, selectedId, onSelect }: TeamBrowserProps) {
  const selected = teams.find((team) => team.id === selectedId) ?? teams[0];
  if (!selected) return <EmptyState title="No teams yet" text="Create a team to group people and boards." />;
  return (
    <div className={styles.teamsGrid}>
      <TeamList teams={teams} selectedId={selected.id} onSelect={onSelect} />
      <TeamMembers key={selected.id} team={selected} />
    </div>
  );
}

/** The Teams page: teams, their people and pending invites. */
export default function TeamsPage() {
  const teams = useTeams();
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [dialog, setDialog] = useState<"team" | "invite" | null>(null);
  /** Closes whichever dialog is open. */
  const close = () => setDialog(null);
  return (
    <>
      <PageHeader title="Teams" subtitle="Who works together, and who is about to join."
        actions={<>
          <Button onClick={() => setDialog("team")}>New team</Button>
          <Button variant="primary" disabled={!teams.data} onClick={() => setDialog("invite")}>Invite person</Button>
        </>} />
      {teams.isPending && <Skeleton variant="table" label="Loading teams" />}
      {teams.isError && !teams.data && <ErrorState error={teams.error} onRetry={() => void teams.refetch()} />}
      {teams.data && <TeamBrowser teams={teams.data} selectedId={selectedId} onSelect={setSelectedId} />}
      <PendingInvites />
      {dialog === "team" && <CreateTeamDialog onClose={close} onCreated={(team) => { setSelectedId(team.id); close(); }} />}
      {dialog === "invite" && <InviteDialog teams={teams.data ?? []} onClose={close} />}
    </>
  );
}
