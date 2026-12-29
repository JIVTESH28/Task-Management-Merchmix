import { expect, test, type Page, type Route } from "@playwright/test";

const ADMIN = { id: "u1", full_name: "Admin User", email: "admin@example.com", role: "admin" };
const JAMES = { id: "u2", full_name: "James Bond", email: "jamesbond@example.com", role: "staff" };
const LINK = { id: "i2", email: "felix@example.com", token: "one-time-token", expires_at: "2027-01-05T12:00:00Z" };

type Reply = { status?: number; body: unknown; delay?: number } | "offline";

const ROUTES: Record<string, Reply> = {
  "POST /auth/refresh": { body: { access_token: "test", token_type: "Bearer", expires_in_seconds: 900, user: ADMIN } },
  "GET /notifications": { body: { notifications: [], unread_count: 0 } },
  "GET /boards": { body: { boards: [] } },
  "GET /teams": { body: { teams: [{ id: "t1", name: "General", member_count: 2 }] } },
  "GET /teams/t1/members": { body: { members: [ADMIN, JAMES] } },
  "GET /invites": { body: { invites: [] } },
};

/** Answers one request, after its delay, so that the browser accepts it together with cookies. */
async function answer(route: Route, reply: Reply) {
  if (reply === "offline") return route.abort();
  await new Promise((resolve) => setTimeout(resolve, reply.delay ?? 0));
  const origin = new URL(route.request().frame().url()).origin;
  const headers = { "access-control-allow-origin": origin, "access-control-allow-credentials": "true" };
  return route.fulfill({ status: reply.status ?? 200, json: reply.body, headers });
}

/** Opens Teams as an admin with some routes replaced, keyed like "POST /teams". Returns a counter per route. */
async function open(page: Page, overrides: Record<string, Reply>) {
  const calls: string[] = [];
  const replies = { ...ROUTES, ...overrides };
  await page.route("**://localhost:80*/**", (route) => {
    const request = route.request();
    const key = `${request.method()} ${new URL(request.url()).pathname}`;
    calls.push(key);
    return answer(route, replies[key] ?? { status: 404, body: null });
  });
  await page.goto("/teams");
  return (key: string) => calls.filter((call) => call === key).length;
}

/** Fills the invite form and double-clicks Create link. */
async function sendInvite(page: Page) {
  await page.getByRole("button", { name: "Invite person" }).click();
  await page.getByLabel("Full name").fill("Felix Leiter");
  await page.getByLabel("Email").fill("felix@example.com");
  await page.getByRole("button", { name: "Create link" }).dblclick();
}

test("does not repeat a failed save by itself, and lets the person try again", async ({ page }) => {
  const count = await open(page, { "POST /teams": "offline" });
  await page.getByRole("button", { name: "New team" }).click();
  await page.getByLabel("Team name").fill("Field agents");
  await page.getByRole("button", { name: "Create team" }).click();
  await expect(page.getByRole("dialog").getByRole("alert")).toContainText("did not respond");
  await page.waitForTimeout(1500);
  expect(count("POST /teams")).toBe(1);
  await expect(page.getByLabel("Team name")).toHaveValue("Field agents");
  await page.getByRole("button", { name: "Create team" }).click();
  await expect.poll(() => count("POST /teams")).toBe(2);
});

test("shows why a person with open tasks cannot be removed", async ({ page }) => {
  const message = "This member still has open tasks in the team.";
  await open(page, { "DELETE /teams/t1/members/u2": { status: 409, body: { error: { code: "conflict", message } } } });
  await page.getByRole("button", { name: "Remove James Bond" }).click();
  await page.getByRole("dialog").getByRole("button", { name: "Remove" }).click();
  await expect(page.getByRole("dialog").getByRole("alert")).toHaveText(message);
});

test("shows a refused invite list and does not ask for it again by itself", async ({ page }) => {
  const count = await open(page, { "GET /invites": { status: 403, body: { error: { code: "forbidden", message: "Only admins can see invites." } } } });
  await expect(page.getByRole("alert")).toContainText("Only admins can see invites.");
  const before = count("GET /invites");
  await page.waitForTimeout(2000);
  expect(count("GET /invites")).toBe(before);
});

test("shows an error when a list cannot be read", async ({ page }) => {
  await open(page, { "GET /teams/t1/members": { body: {} } });
  await expect(page.getByRole("region", { name: "People in General" }).getByRole("alert")).toContainText("could not read");
});

test("sends one invite on a double click and survives Escape while the link is on its way", async ({ page }) => {
  const count = await open(page, { "POST /invites": { status: 201, body: LINK, delay: 1000 } });
  await sendInvite(page);
  await page.keyboard.press("Escape");
  await expect(page.getByLabel("Invite link")).toHaveValue(/#one-time-token$/);
  expect(count("POST /invites")).toBe(1);
});

test("selects the link when the browser refuses to copy", async ({ page }) => {
  await page.addInitScript(() => { navigator.clipboard.writeText = () => Promise.reject(new Error("refused")); });
  await open(page, { "POST /invites": { status: 201, body: LINK } });
  await sendInvite(page);
  await page.getByRole("button", { name: "Copy link" }).click();
  await expect(page.getByRole("dialog")).toContainText("Copy did not work.");
  expect(await page.evaluate(() => getSelection()?.toString())).toMatch(/#one-time-token$/);
});
