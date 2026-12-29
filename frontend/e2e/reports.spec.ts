import { expect, test, type Page, type Route } from "@playwright/test";

const ADMIN = { id: "u1", full_name: "Admin User", email: "admin@example.com", role: "admin" };
const EMPTY_REPORT = {
  total: 0, completed: 0, completion_percent: 0, overdue: 0, due_soon: 0,
  by_status: { todo: 0, in_progress: 0, in_review: 0, done: 0 }, by_priority: { low: 0, medium: 0, high: 0 },
  by_assignee: [], daily: [],
};
const RECOVERED = "No tasks here yet";

type Reply = { status?: number; body: unknown } | "offline";

/** Sends a reply that the browser accepts together with cookies. */
const answer = (route: Route, reply: Reply) => reply === "offline" ? route.abort() : route.fulfill({
  status: reply.status ?? 200, json: reply.body,
  headers: { "access-control-allow-origin": new URL(route.request().frame().url()).origin, "access-control-allow-credentials": "true" },
});

/** Opens Progress as an admin. `report` gets the number of the try, from 1. Returns a counter of tries. */
async function open(page: Page, report: (attempt: number) => Reply, lists: Reply = { body: { teams: [], boards: [] } }) {
  let attempts = 0;
  await page.route("**://localhost:80*/**", (route) => {
    const { pathname } = new URL(route.request().url());
    if (pathname === "/reports/progress") return answer(route, report(++attempts));
    if (pathname === "/teams" || pathname === "/boards") return answer(route, lists);
    if (pathname === "/auth/refresh") return answer(route, { body: { access_token: "test", token_type: "Bearer", expires_in_seconds: 900, user: ADMIN } });
    return answer(route, { body: { notifications: [], unread_count: 0 } });
  });
  await page.goto("/progress");
  return () => attempts;
}

test("recovers by itself from a short outage", async ({ page }) => {
  const down = { status: 503, body: { error: { code: "unavailable", message: "The database is busy." } } };
  const attempts = await open(page, (attempt) => attempt === 1 ? down : { body: EMPTY_REPORT });
  await expect(page.getByText(RECOVERED)).toBeVisible();
  expect(attempts()).toBeGreaterThan(1);
});

for (const [name, reply, message] of [
  ["the network is down", "offline", "did not respond"],
  ["the answer is not a report", { body: { total: 3 } }, "could not read"],
  ["access is refused", { status: 403, body: { error: { code: "forbidden", message: "Not for you." } } }, "Not for you."],
] as [string, Reply, string][]) {
  test(`shows an error, no numbers, and loads again on request when ${name}`, async ({ page }) => {
    let broken = true;
    await open(page, () => broken ? reply : { body: EMPTY_REPORT });
    await expect(page.getByRole("alert")).toContainText(message, { timeout: 10_000 });
    await expect(page.getByLabel("Key numbers")).toHaveCount(0);
    broken = false;
    await page.getByRole("button", { name: "Try again" }).click();
    await expect(page.getByText(RECOVERED)).toBeVisible();
  });
}

test("keeps the report when only the filters fail", async ({ page }) => {
  await open(page, () => ({ body: EMPTY_REPORT }), { status: 500, body: null });
  await expect(page.getByText("The team and board filters did not load.")).toBeVisible();
  await expect(page.getByText(RECOVERED)).toBeVisible();
});
