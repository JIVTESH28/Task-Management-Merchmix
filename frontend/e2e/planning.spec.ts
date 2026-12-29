import type { FakeApi } from "./fakeApi";
import { expect, refusal, task, test } from "./fakeApi";

const DOWN = () => refusal(500, "internal", "The server had a problem.");
const ENTRY = {
  id: "e1", task_id: "t1", task_title: "Write the brief", user_name: "Admin", source: "timer", work_date: "2026-12-29",
  started_at: new Date(Date.now() - 65_000).toISOString(), minutes: null, note: "", created_at: "2026-12-29T10:00:00Z",
};

/** Answers the routes of the time and planning screens with nothing in them. */
const empty = (api: FakeApi) => Object.assign(api.override, {
  "GET /timer": () => ({ body: { entry: null } }),
  "GET /teams": () => ({ body: { teams: [] } }),
  "GET /calendar": () => ({ body: { tasks: [], days: [], truncated: false } }),
  "GET /tasks/t1/time": () => ({ body: { entries: [], total_minutes: 0 } }),
  "GET /tasks/t1/history": () => ({ body: { events: [] } }),
  "GET /reports/performance": () => ({ body: { teams: [], people: [] } }),
  "GET /reports/burndown": () => ({ body: { days: [] } }),
  "GET /reports/accomplishments": () => ({ body: { items: [], total: 0 } }),
});

for (const path of ["/calendar", "/roadmap"]) {
  test(`${path} shows a failure and loads on Try again`, async ({ open, page }) => {
    let broken = true;
    await open(path, "admin", (api) => {
      empty(api);
      api.override["GET /calendar"] = () => (broken ? DOWN() : { body: { tasks: [], days: [], truncated: false } });
    });
    await expect(page.getByRole("alert")).toContainText("The server had a problem.");
    broken = false;
    await page.getByRole("button", { name: "Try again" }).click();
    await expect(page.getByRole("alert")).toHaveCount(0);
  });
}

test("a list that is not a list is an error, not a crash", async ({ open, page }) => {
  await open("/calendar", "staff", (api) => { empty(api); api.override["GET /calendar"] = () => ({ body: {} }); });
  await expect(page.getByRole("alert")).toContainText("could not read");
});

test("one failed part of Performance leaves the others", async ({ open, page }) => {
  await open("/performance", "staff", (api) => { empty(api); api.override["GET /reports/burndown"] = DOWN; });
  await expect(page.getByRole("alert")).toHaveCount(1);
  await expect(page.getByRole("heading", { name: "Accomplishments" })).toBeVisible();
  await expect(page.getByRole("heading", { name: "You", exact: true })).toBeVisible();
});

test("a wrong period is explained and not sent", async ({ open, page }) => {
  const api = await open("/performance", "staff", empty);
  await page.getByRole("button", { name: /^Period/ }).click();
  await page.getByRole("option", { name: "Own dates" }).click();
  await expect(page.getByRole("heading", { name: "Accomplishments" })).toBeVisible();
  const before = api.count("GET /reports/performance");
  await page.getByLabel("From").fill("2027-12-01");
  await expect(page.getByRole("alert")).toContainText("cannot be before");
  expect(api.count("GET /reports/performance")).toBe(before);
});

test("failed time and history leave the task usable", async ({ open, page }) => {
  await open("/my-tasks/task/t1", "admin", (api) => {
    empty(api);
    api.tasks = [task("t1", "Write the brief")];
    api.override["GET /tasks/t1/time"] = DOWN;
    api.override["GET /tasks/t1/history"] = DOWN;
  });
  const panel = page.getByRole("complementary", { name: "Task details" });
  await expect(panel.getByRole("alert")).toHaveCount(2);
  await expect(panel.getByRole("button", { name: /^Status/ })).toBeEnabled();
});

test("a refused time entry keeps what was typed", async ({ open, page }) => {
  await open("/my-tasks/task/t1", "admin", (api) => {
    empty(api);
    api.tasks = [task("t1", "Write the brief")];
    api.override["POST /tasks/t1/time"] = () => refusal(400, "invalid_input", "This day is in the future.");
  });
  await page.getByRole("button", { name: "Add time" }).click();
  await page.getByRole("button", { name: "Save time" }).click();
  await expect(page.getByRole("alert")).toContainText("between 1 minute and 24 hours");
  await page.getByLabel("Hours").fill("2");
  await page.getByRole("button", { name: "Save time" }).click();
  await expect(page.getByRole("alert")).toContainText("in the future");
  await expect(page.getByLabel("Hours")).toHaveValue("2");
});

test("a timer that cannot be stopped says so and keeps running", async ({ open, page }) => {
  await open("/calendar", "admin", (api) => {
    empty(api);
    api.override["GET /timer"] = () => ({ body: { entry: ENTRY } });
    api.override["POST /timer/stop"] = DOWN;
  });
  const chip = page.getByRole("group", { name: "Running timer" });
  await chip.getByRole("button", { name: "Stop timer" }).click();
  await expect(page.getByText("Timer not stopped")).toBeVisible();
  await expect(chip.getByRole("timer")).toContainText("0:01:");
});

test("the roadmap opens at today and Today scrolls back to it", async ({ open, page }) => {
  await page.clock.setFixedTime(new Date("2026-12-29T12:00:00"));
  await open("/roadmap", "admin", (api) => {
    empty(api);
    api.override["GET /calendar"] = () => ({ body: { tasks: [task("t1", "Write the brief", { due_date: "2026-12-29" })], days: [], truncated: false } });
  });
  const line = page.getByTitle("Today", { exact: true });
  await expect(line).toBeInViewport();
  await page.getByRole("region", { name: "Timeline" }).evaluate((box) => { box.scrollLeft = 0; });
  await expect(line).not.toBeInViewport();
  await page.getByRole("button", { name: "Today" }).click();
  await expect(line).toBeInViewport();
});

for (const width of [1200, 700, 375]) {
  test(`nothing scrolls sideways at ${width} px`, async ({ open, page }) => {
    await page.setViewportSize({ width, height: 800 });
    await open("/calendar", "admin", (api) => { empty(api); api.override["GET /timer"] = () => ({ body: { entry: ENTRY } }); });
    for (const name of ["Calendar", "Roadmap", "Performance"]) {
      await page.getByRole("link", { name }).click();
      await expect(page.getByRole("heading", { level: 1, name })).toBeVisible();
      await expect(page.locator("[aria-busy=true]")).toHaveCount(0);
      expect(await page.evaluate(() => document.documentElement.scrollWidth - innerWidth)).toBeLessThanOrEqual(0);
    }
  });
}
