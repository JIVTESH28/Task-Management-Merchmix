import { expect, test, type Page } from "@playwright/test";
import { ADMIN, BOND, choose, signIn } from "./steps";

/** Runs after happy-path.spec.ts, on the 5 tasks it leaves behind. */
test.describe.configure({ mode: "serial" });

const NEWCOMER = { name: "Eve Newcomer", email: "eve@example.com", password: "Newcomer@12345" };
let problems: string[] = [];

test.beforeEach(({ page }) => {
  problems = [];
  page.on("pageerror", (error) => problems.push(error.message));
  page.on("console", (message) => {
    if (["error", "warning"].includes(message.type()) && !/status of 401/.test(message.text())) problems.push(message.text());
  });
});
test.afterEach(() => expect(problems).toEqual([]));

/** Opens a page from the main menu. */
const open = (page: Page, name: string) =>
  page.getByRole("navigation", { name: "Main" }).getByRole("link", { name, exact: true }).click();

/** Returns one headline number from the Progress page. */
const keyNumber = (page: Page, label: string) =>
  page.getByRole("region", { name: "Key numbers" }).locator("dl", { hasText: label }).locator("dd").first();

test("a dragged card keeps its place, and its history says who moved it", async ({ page }) => {
  await page.goto("/");
  await signIn(page, BOND);
  await open(page, "Board");
  const card = page.getByTestId("card").filter({ hasText: "Return field equipment" });
  const column = page.getByRole("region", { name: "In progress", exact: true });
  const [from, to] = [await card.boundingBox(), await column.boundingBox()];
  await page.mouse.move(from!.x + 40, from!.y + 20);
  await page.mouse.down();
  await page.mouse.move(from!.x + 60, from!.y + 30, { steps: 4 });
  const saved = page.waitForResponse((response) => response.url().endsWith("/move"));
  await page.mouse.move(to!.x + 80, to!.y + 110, { steps: 10 });
  await page.mouse.up();
  expect((await saved).status()).toBe(200);
  await page.reload();
  await expect(column.getByRole("link", { name: "Return field equipment" })).toBeVisible();
  await column.getByRole("link", { name: "Return field equipment" }).click();
  await expect(page.getByRole("region", { name: "History" }).locator("li").first()).toContainText("James Bond");
});

test("time can be tracked, added and deleted", async ({ page }) => {
  await page.goto("/");
  await signIn(page, BOND);
  await page.getByRole("link", { name: "Review mission briefing" }).click();
  const time = page.getByRole("region", { name: "Time", exact: true });
  await time.getByRole("button", { name: "Start timer" }).click();
  await expect(page.getByRole("group", { name: "Running timer" })).toBeVisible();
  await time.getByRole("button", { name: "Stop timer" }).click();
  await expect(time.getByRole("button", { name: "Start timer" })).toBeVisible();
  await time.getByRole("button", { name: "Add time" }).click();
  await time.getByLabel("Hours").fill("1");
  await time.getByLabel("Minutes").fill("30");
  await time.getByRole("button", { name: "Save time" }).click();
  const entry = time.locator("li", { hasText: "1h 30m" });
  await expect(entry).toBeVisible();
  await entry.getByRole("button", { name: /^Delete/ }).click();
  await page.getByRole("button", { name: "Delete time" }).click();
  await expect(entry).toHaveCount(0);
});

test("a new status, a subtask and a link work, and Progress counts them", async ({ page }) => {
  await page.goto("/");
  await signIn(page, ADMIN);
  await expect(page.getByRole("heading", { name: "All tasks" })).toBeVisible();
  await open(page, "Board");
  await page.getByRole("button", { name: "Add status" }).click();
  await page.getByRole("dialog").getByLabel("Name").fill("Ready to ship");
  await page.getByRole("dialog").getByRole("button", { name: "Add status" }).click();
  await expect(page.getByRole("region", { name: "Ready to ship" })).toBeVisible();
  await choose(page, "Status of Update the staff handbook", "Ready to ship");
  await expect(page.getByRole("region", { name: "Ready to ship" }).getByTestId("card")).toHaveCount(1);
  await choose(page, "Status of Prepare the quarterly budget", "Done");
  await page.getByRole("link", { name: "Prepare the quarterly budget" }).click();
  const links = page.getByRole("region", { name: "Linked tasks" });
  await choose(page, "Task to link", "Update the staff handbook");
  await links.getByRole("button", { name: "Link", exact: true }).click();
  await expect(links.getByRole("link", { name: "Update the staff handbook" })).toBeVisible();
  await page.getByLabel("New subtask").fill("Check last year's numbers");
  await page.getByRole("button", { name: "Add", exact: true }).click();
  await expect(page.getByRole("region", { name: "Subtasks" }).getByRole("link", { name: "Check last year's numbers" })).toBeVisible();
  await page.getByRole("button", { name: "Close task details" }).click();
  await open(page, "Progress");
  await expect(keyNumber(page, "Open")).toHaveText("5");
  // 1 of 6. The API rounds percentages down.
  await expect(keyNumber(page, "Completed")).toHaveText("16%");
  for (const name of ["Calendar", "Roadmap", "Performance"]) {
    await open(page, name);
    await expect(page.getByRole("heading", { name, exact: true })).toBeVisible();
  }
});

test("an invited person joins, signs in with a code and sees no one else's work", async ({ page }) => {
  await page.goto("/");
  await signIn(page, ADMIN);
  await open(page, "Teams");
  await page.getByRole("button", { name: "Invite person" }).click();
  await page.getByLabel("Full name").fill(NEWCOMER.name);
  await page.getByLabel("Email").fill(NEWCOMER.email);
  await page.getByRole("button", { name: "Create link" }).click();
  const link = await page.getByLabel("Invite link").inputValue();
  await page.getByRole("button", { name: "Done" }).click();
  await page.getByRole("button", { name: "Sign out" }).click();
  await expect(page.getByRole("heading", { name: "Sign in" })).toBeVisible();

  await page.goto(link);
  await page.getByLabel(/^Password \(/).fill(NEWCOMER.password);
  await page.getByLabel("Confirm password").fill(NEWCOMER.password);
  const joined = page.waitForResponse((response) => response.url().endsWith("/invites/accept"));
  await page.getByRole("button", { name: "Create account" }).click();
  expect((await joined).status()).toBe(201);
  await page.goto("/login");
  await signIn(page, NEWCOMER);
  await expect(page.getByRole("heading", { name: "My tasks" })).toBeVisible();
  await expect(page.locator("tbody tr")).toHaveCount(0);
  await expect(page.getByText("James Bond")).toHaveCount(0);
});
