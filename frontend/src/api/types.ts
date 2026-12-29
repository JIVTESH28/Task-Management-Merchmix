export type Role = "admin" | "staff";
/** The key of a status. The names and order come from GET /statuses. */
export type Status = string;
export type StatusCategory = "todo" | "active" | "done";
export interface StatusInfo { key: Status; name: string; category: StatusCategory; position: number; built_in: boolean }
export type Priority = "low" | "medium" | "high";
export type LinkKind = "blocks" | "relates_to" | "duplicates";
export type Relation = LinkKind | "blocked_by" | "duplicated_by";

export interface User { id: string; full_name: string; email: string; role: Role }
export interface Session { access_token: string; token_type: string; expires_in_seconds: number; user: User }
export interface LoginChallenge { login_challenge_id: string; expires_in_seconds: number; message: string }

export interface Task {
  id: string; title: string; description: string; status: Status; priority: Priority;
  assigned_to: string | null; assigned_to_name: string | null;
  board_id: string; parent_id: string | null;
  start_date: string | null; due_date: string | null; completed_at: string | null;
  position: number; subtask_count: number; subtasks_done: number;
  created_at: string; updated_at: string;
}
export interface TaskRef { id: string; title: string; status: Status; assigned_to_name: string | null; due_date: string | null }
export interface TaskLink { id: string; relation: Relation; task: TaskRef }
export interface TaskDetail { task: Task; parent: TaskRef | null; subtasks: TaskRef[]; links: TaskLink[] }
export interface MyTasks {
  user: Pick<User, "email" | "role">; tasks: Task[];
  summary: { total_assigned_tasks: number }; cache: { hit: boolean };
}

export interface Team { id: string; name: string; member_count: number }
export interface Board { id: string; team_id: string; team_name: string; name: string }
export interface Notification { id: string; message: string; task_id: string; read: boolean; created_at: string }
export interface Invite { id: string; email: string; full_name: string; role: Role; expires_at: string }
export interface CreatedInvite { id: string; email: string; token: string; expires_at: string }

export interface Progress {
  total: number; completed: number; completion_percent: number; overdue: number; due_soon: number;
  by_status: Record<Status, number>; by_priority: Record<Priority, number>;
  by_assignee: { email: string; full_name: string; total: number; completed: number; overdue: number }[];
  daily: { date: string; created: number; completed: number }[];
}

export interface TaskPage { tasks: Task[]; total: number }
export interface BoardTasks { board: Board; tasks: Task[]; truncated: boolean }
export interface NotificationList { notifications: Notification[]; unread_count: number }

export interface TimeEntry {
  id: string; task_id: string; task_title: string; user_name: string; source: "timer" | "manual";
  work_date: string; started_at: string | null; minutes: number | null; note: string; created_at: string;
}
export interface TaskTime { entries: TimeEntry[]; total_minutes: number }
export type EventKind = "created" | "status" | "priority" | "assignee" | "dates" | "details";
export interface TaskEvent { id: string; kind: EventKind; from: string | null; to: string | null; actor_name: string | null; created_at: string }
export interface Calendar { tasks: Task[]; days: { date: string; completed: number; minutes: number }[]; truncated: boolean }
interface Results { assigned: number; completed: number; on_time: number; late: number; overdue: number; minutes: number }
export interface TeamResults extends Results { id: string; name: string; members: number | null }
export interface PersonResults extends Results { email: string; full_name: string }
export interface Performance { teams: TeamResults[]; people: PersonResults[] }
export interface Accomplishment {
  task: TaskRef; team_name: string; board_name: string; completed_at: string; on_time: boolean | null; minutes: number;
}
export interface Accomplishments { items: Accomplishment[]; total: number }
export interface Burndown { days: { date: string; remaining: number; added: number; completed: number }[] }
