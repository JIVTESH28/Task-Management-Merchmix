import { expect, test, type Page } from "@playwright/test";

const API = process.env.LIVE_API_URL;
const SHOTS = "../docs/screenshots";
const ADMIN = { email: "admin@example.com", password: "Admin@12345" };
const BOND = { email: "jamesbond@example.com", password: "Bond@12345" };
const TASKS = [
  ["Review mission briefing", "High"], ["Book travel to Geneva", "Medium"], ["Return field equipment", "Low"],
  ["Prepare the quarterly budget", "High"], ["Update the staff handbook", "Medium"],
];
const ASSIGNED = TASKS.slice(0, 3).map(([title]) => title);

/** Signs in through both steps. The code comes from the development email log. */
async function signIn(page: Page, { email, password }: typeof ADMIN) {
  await page.getByLabel("Email").fill(email);
  await page.getByLabel("Password", { exact: true }).fill(password);
  const answer = page.waitForResponse((response) => response.url().endsWith("/auth/login") && response.request().method() === "POST");
  await page.getByRole("button", { name: "Continue" }).click();
  expect(await (await answer).json()).not.toHaveProperty("access_token");
  await expect(page.getByRole("heading", { name: "Enter your code" })).toBeVisible();
  const { code } = await (await page.request.get(`${API}/dev/email-logs/latest?email=${email}`)).json();
  await page.getByLabel("Code", { exact: true }).fill(code);
  await page.getByRole("button", { name: "Sign in", exact: true }).click();
}

/** Picks an option from one of the app's dropdowns. */
async function choose(page: Page, label: string, option: string) {
  await page.getByRole("button", { name: new RegExp(`^${label}: `) }).click();
  await page.getByRole("option", { name: option }).click();
}

test("admin plans, James Bond works, both through the real API", async ({ page }) => {
  const problems: string[] = [];
  page.on("pageerror", (error) => problems.push(error.message));
  page.on("console", (message) => {
    if (["error", "warning"].includes(message.type()) && !/status of 40[13]/.test(message.text())) problems.push(message.text());
  });

  await page.goto("/");
  await expect(page.getByRole("heading", { name: "Sign in" })).toBeVisible();
  await page.screenshot({ path: `${SHOTS}/1-sign-in.png` });

  await signIn(page, ADMIN);
  await expect(page.getByRole("heading", { name: "All tasks" })).toBeVisible();
  await expect(page.getByText("No tasks yet")).toBeVisible();

  for (const [title, priority] of TASKS) {
    await page.getByRole("button", { name: "New task" }).click();
    await page.getByLabel("Title").fill(title);
    await choose(page, "Priority", priority);
    await page.getByRole("button", { name: "Create task" }).click();
    await expect(page.getByRole("dialog")).toBeHidden();
    await expect(page.getByRole("link", { name: title })).toBeVisible();
  }
  await expect(page.locator("tbody tr")).toHaveCount(5);

  for (const title of ASSIGNED) await page.getByLabel(`Select ${title}`).check();
  await choose(page, "Assign to", "James Bond");
  await page.getByRole("button", { name: "Assign", exact: true }).click();
  await expect(page.getByText("3 tasks assigned")).toBeVisible();
  await expect(page.locator("tbody tr", { hasText: "James Bond" })).toHaveCount(3);
  await page.screenshot({ path: `${SHOTS}/2-admin-tasks.png` });

  await page.getByRole("button", { name: "Sign out" }).click();
  await signIn(page, BOND);
  await expect(page.getByRole("heading", { name: "My tasks" })).toBeVisible();
  await expect(page.locator("tbody tr")).toHaveCount(3);
  for (const title of ASSIGNED) await expect(page.getByRole("link", { name: title })).toBeVisible();
  await page.getByRole("button", { name: "Refresh" }).click();
  await expect(page.getByText("Loaded from cache")).toBeVisible();

  await page.getByRole("button", { name: "New task" }).click();
  await expect(page.getByText("You cannot create tasks")).toBeVisible();
  await page.screenshot({ path: `${SHOTS}/3-staff-blocked.png` });

  await page.getByRole("button", { name: "Notifications, 3 unread" }).click();
  await expect(page.getByRole("region", { name: "Notifications" }).locator("li")).toHaveCount(3);
  await page.getByRole("button", { name: "Mark all as read" }).click();
  await expect(page.getByRole("button", { name: "Notifications", exact: true })).toBeVisible();
  await page.keyboard.press("Escape");

  await page.getByRole("link", { name: "Board", exact: true }).click();
  await expect(page.getByRole("link", { name: ASSIGNED[0], exact: true })).toBeVisible();
  await expect(page.getByRole("link", { name: TASKS[3][0], exact: true })).toHaveCount(0);
  await page.screenshot({ path: `${SHOTS}/4-board.png` });
  await page.getByRole("link", { name: "Progress" }).click();
  await expect(page.getByRole("heading", { name: "Progress", exact: true })).toBeVisible();
  await page.waitForTimeout(800);
  await page.screenshot({ path: `${SHOTS}/5-progress.png` });

  await page.goto("/teams");
  await expect(page.getByRole("button", { name: "Invite person" })).toHaveCount(0);
  await page.reload();
  await expect(page.getByRole("button", { name: "Sign out" })).toBeVisible();
  const stored = await page.evaluate(() => JSON.stringify({ ...localStorage, ...sessionStorage }));
  expect(stored).not.toMatch(/eyJ|token/i);
  await page.getByRole("button", { name: "Sign out" }).click();
  await expect(page.getByRole("heading", { name: "Sign in" })).toBeVisible();
  expect(problems).toEqual([]);
});
