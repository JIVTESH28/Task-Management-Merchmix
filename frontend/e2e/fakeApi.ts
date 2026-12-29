import { expect, test as base, type Page, type Request } from "@playwright/test";
import type { Board, Role, StatusInfo, Task, TaskDetail, User } from "../src/api/types";

export const ADMIN: User = { id: "u1", full_name: "Admin", email: "admin@example.com", role: "admin" };
export const JAMES: User = { id: "u2", full_name: "James Bond", email: "jamesbond@example.com", role: "staff" };
const BOARD: Board = { id: "b1", team_id: "t1", team_name: "General", name: "General" };

const BUILT_IN: StatusInfo[] = [
  { key: "todo", name: "To do", category: "todo", position: 1, built_in: true },
  { key: "in_progress", name: "In progress", category: "active", position: 2, built_in: true },
  { key: "in_review", name: "In review", category: "active", position: 3, built_in: true },
  { key: "done", name: "Done", category: "done", position: 4, built_in: true },
];

/** Builds a task from the contract's type. */
export const task = (id: string, title: string, fields: Partial<Task> = {}): Task => ({
  id, title, description: "", status: "todo", priority: "medium", assigned_to: null, assigned_to_name: null,
  board_id: BOARD.id, parent_id: null, start_date: null, due_date: null, completed_at: null, position: 0,
  subtask_count: 0, subtasks_done: 0, created_at: "2026-12-29T10:00:00Z", updated_at: "2026-12-29T10:00:00Z", ...fields,
});

/** An error answer in the contract's shape. */
export const refusal = (status: number, code: string, message: string, headers: Record<string, string> = {}) =>
  ({ status, body: { error: { code, message } }, headers });

interface Answer { status?: number; body?: unknown; headers?: Record<string, string>; delay?: number }
type Handler = (request: Request) => Answer | "offline" | Promise<Answer | "offline">;

/** A tiny stand-in for the API, for failures and states that are hard to cause for real. */
export class FakeApi {
  calls: string[] = [];
  tasks: Task[] = [];
  statuses = BUILT_IN;
  /** Replaces the answer of a route, keyed like "POST /tasks". */
  override: Record<string, Handler> = {};

  constructor(private page: Page, private role: Role | null) {}

  /** Counts the calls to one route. */
  count = (key: string) => this.calls.filter((call) => call === key).length;

  /** Starts answering the app's requests. */
  start = () => this.page.route("**://localhost:80*/**", async (route) => {
    const request = route.request();
    const key = `${request.method()} ${new URL(request.url()).pathname}`;
    this.calls.push(key);
    const answer = await (this.override[key] ?? ((r: Request) => this.answer(key, r)))(request);
    if (answer === "offline") return route.abort();
    await new Promise((resolve) => setTimeout(resolve, answer.delay ?? 0));
    const cors = {
      "access-control-allow-origin": new URL(this.page.url()).origin, "access-control-allow-credentials": "true",
      "access-control-expose-headers": "Retry-After",
    };
    const body = answer.body === undefined ? "" : JSON.stringify(answer.body);
    await route.fulfill({ status: answer.status ?? 200, body, contentType: "application/json", headers: { ...cors, ...answer.headers } });
  });

  /** Gives the normal answer of a route. */
  private answer(key: string, request: Request): Answer {
    const me = this.role === "admin" ? ADMIN : JAMES;
    const id = key.split("/")[2];
    const found = this.tasks.find((item) => item.id === id);
    if (key === "POST /auth/refresh") {
      if (!this.role) return refusal(401, "unauthorized", "Sign in to continue.");
      return { body: { access_token: "t", token_type: "Bearer", expires_in_seconds: 900, user: me } };
    }
    if (key === "GET /statuses") return { body: { statuses: this.statuses } };
    if (key === "GET /notifications") return { body: { notifications: [], unread_count: 0 } };
    if (key === "GET /users") return { body: { users: [ADMIN, JAMES] } };
    if (key === "GET /boards") return { body: { boards: [BOARD] } };
    if (key === "GET /tasks") return { body: { tasks: this.tasks, total: this.tasks.length } };
    if (key === "GET /boards/b1/tasks") return { body: { board: BOARD, tasks: this.tasks, truncated: false } };
    if (key === "GET /tasks/view-my-tasks") {
      return { body: { user: me, tasks: this.tasks, summary: { total_assigned_tasks: this.tasks.length }, cache: { hit: false } } };
    }
    if (key === "POST /tasks/assign") {
      const { task_ids } = request.postDataJSON();
      this.tasks = this.tasks.map((item) => (task_ids.includes(item.id) ? { ...item, assigned_to: JAMES.email, assigned_to_name: JAMES.full_name } : item));
      return { body: { tasks: this.tasks.filter((item) => task_ids.includes(item.id)), assigned_count: task_ids.length } };
    }
    if (found && key.endsWith("/move")) return { body: this.move(found, request.postDataJSON()) };
    if (found && key.startsWith("GET")) return { body: { task: found, parent: null, subtasks: [], links: [] } satisfies TaskDetail };
    return refusal(404, "not_found", "This route does not exist.");
  }

  /** Moves a task the way the contract describes. */
  private move(moved: Task, { status, after_id, before_id }: { status: Task["status"]; after_id?: string; before_id?: string }): Task {
    const next = { ...moved, status };
    const rest = this.tasks.filter((item) => item !== moved);
    const above = rest.findIndex((item) => item.id === after_id);
    const below = rest.findIndex((item) => item.id === before_id);
    rest.splice(above >= 0 ? above + 1 : below >= 0 ? below : rest.length, 0, next);
    this.tasks = rest;
    return next;
  }
}

/** Gives each test a function that opens a page as a role. Fails the test on any console problem or uncaught error. */
export const test = base.extend<{ open: (path: string, role: Role | null, setup?: (api: FakeApi) => void) => Promise<FakeApi> }>({
  open: async ({ page }, provide) => {
    const problems: string[] = [];
    page.on("pageerror", (error) => problems.push(error.message));
    page.on("console", (message) => {
      // Chrome logs every 4xx, 5xx and dropped request itself. The tests cause those on purpose.
      const isNetworkLine = message.text().startsWith("Failed to load resource");
      if (["error", "warning"].includes(message.type()) && !isNetworkLine) problems.push(message.text());
    });
    await provide(async (path, role, setup) => {
      const api = new FakeApi(page, role);
      setup?.(api);
      await api.start();
      await page.goto(path);
      return api;
    });
    expect(problems).toEqual([]);
  },
});

export { expect };
