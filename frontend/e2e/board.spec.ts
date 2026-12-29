import type { Page } from "@playwright/test";
import type { StatusInfo } from "../src/api/types";
import { expect, refusal, task, test, type FakeApi } from "./fakeApi";

/** Fills the fake API with a small board. */
const board = (api: FakeApi) => {
  api.tasks = [task("a", "First"), task("b", "Second"), task("c", "Third"), task("x", "Other", { status: "in_progress" })];
};

/** Lists the card titles in one column. */
const titles = (page: Page, column: string) => page.getByRole("region", { name: column }).getByRole("heading", { level: 3 });

/** Drags a card with the mouse onto another card, past its middle when `after` is set. */
async function drag(page: Page, from: string, to: string, after = false) {
  const card = (title: string) => page.getByTestId("card").filter({ has: page.getByRole("link", { name: title }) });
  const start = (await card(from).boundingBox())!;
  const end = (await card(to).boundingBox())!;
  await page.mouse.move(start.x + 40, start.y + 60);
  await page.mouse.down();
  await page.mouse.move(start.x + 50, start.y + 65, { steps: 3 });
  await page.mouse.move(end.x + 40, end.y + 60 + (after ? 130 : -20), { steps: 8 });
  await page.mouse.up();
  // The drag library ignores a press in the first milliseconds after a drop. No person is that fast.
  await page.waitForTimeout(100);
}

test("drags by mouse within a column and into another", async ({ page, open }) => {
  const api = await open("/boards/b1", "admin", board);
  await drag(page, "First", "Third", true);
  await expect(titles(page, "To do")).toHaveText(["Second", "Third", "First"]);
  await drag(page, "Second", "Other");
  await expect(titles(page, "In progress")).toHaveText(["Second", "Other"]);
  await expect.poll(() => api.tasks.filter(({ status }) => status === "in_progress").map(({ id }) => id)).toEqual(["b", "x"]);
  await page.reload();
  await expect(titles(page, "To do")).toHaveText(["Third", "First"]);
});

test("moves by keyboard and speaks each step", async ({ page, open }) => {
  await open("/boards/b1", "admin", board);
  await page.getByRole("button", { name: "Move First" }).focus();
  await page.keyboard.press("Space");
  await expect(page.getByText("First is over To do, position 1 of 3.")).toBeAttached();
  await page.waitForTimeout(100);
  await page.keyboard.press("ArrowRight");
  await expect(page.getByText(/First is over In progress/)).toBeAttached();
  await page.keyboard.press("Space");
  await expect(page.getByText(/First was dropped in In progress/)).toBeAttached();
  await expect(titles(page, "In progress")).toContainText(["First"]);
});

test("Escape cancels a drag without a request", async ({ page, open }) => {
  const api = await open("/boards/b1", "admin", board);
  await page.getByRole("button", { name: "Move First" }).focus();
  await page.keyboard.press("Space");
  await page.waitForTimeout(100);
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Escape");
  await expect(titles(page, "To do")).toHaveText(["First", "Second", "Third"]);
  expect(api.calls.some((call) => call.endsWith("/move"))).toBe(false);
});

test("quick moves are sent in order, and only the failed one goes back", async ({ page, open }) => {
  const api = await open("/boards/b1", "admin", board);
  let release = () => {};
  const released = new Promise<void>((resolve) => { release = resolve; });
  api.override["POST /tasks/a/move"] = () => released.then(() => refusal(503, "unavailable", "Busy."));
  await drag(page, "First", "Other");
  await expect(titles(page, "In progress")).toHaveText(["First", "Other"]);
  await drag(page, "Second", "Other", true);
  await expect(titles(page, "In progress")).toHaveText(["First", "Other", "Second"]);
  release();
  await expect(page.getByText("The task was moved back")).toBeVisible();
  await expect(titles(page, "In progress")).toHaveText(["Other", "Second"]);
  await expect(titles(page, "To do")).toHaveText(["First", "Third"]);
  delete api.override["POST /tasks/a/move"];
  await page.getByRole("button", { name: "Try again" }).click();
  await expect(titles(page, "In progress")).toContainText(["First"]);
  expect(api.calls.filter((call) => call.endsWith("/move"))).toEqual(["POST /tasks/a/move", "POST /tasks/b/move", "POST /tasks/a/move"]);
});

test("the status dropdown on a card moves it, and the filters are sent to the API", async ({ page, open }) => {
  await open("/boards/b1", "admin", board);
  await page.getByRole("button", { name: "Status of Second: To do" }).click();
  await page.getByRole("option", { name: "Done" }).click();
  await expect(titles(page, "Done")).toHaveText(["Second"]);
  const filtered = page.waitForRequest((request) => request.url().includes("priority=high"));
  await page.getByRole("button", { name: "Priority: Any priority" }).click();
  await page.getByRole("option", { name: "High" }).click();
  await filtered;
  await page.getByRole("button", { name: "Table" }).click();
  await expect(page.getByRole("table")).toBeVisible();
});

test("a task opens at its own address and closes again", async ({ page, open }) => {
  await open("/boards/b1/task/a?priority=high", "admin", board);
  const panel = page.getByRole("complementary", { name: "Task details" });
  await expect(panel.getByLabel("Title")).toHaveValue("First");
  await page.keyboard.press("Escape");
  await expect(panel).toBeHidden();
  await expect(page).toHaveURL(/\/boards\/b1\?priority=high$/);
});

test("an admin adds, uses, moves and deletes a status", async ({ page, open }) => {
  const inTest: StatusInfo = { key: "in_test", name: "In test", category: "active", position: 5, built_in: false };
  const api = await open("/boards/b1", "admin", board);
  api.override["POST /statuses"] = (request) => {
    expect(request.postDataJSON()).toEqual({ name: "In test", category: "active" });
    api.statuses = [...api.statuses.slice(0, 3), inTest, api.statuses[3]];
    return { status: 201, body: inTest };
  };
  await page.getByRole("button", { name: "Add status" }).click();
  await page.getByLabel("Name").fill("In test");
  await page.getByRole("dialog").getByRole("button", { name: "Add status" }).dblclick();
  await expect(page.getByRole("region", { name: "In test" })).toBeVisible();
  expect(api.count("POST /statuses")).toBe(1);
  await page.getByRole("button", { name: "Status of First: To do" }).click();
  await page.getByRole("option", { name: "In test" }).click();
  await expect(titles(page, "In test")).toHaveText(["First"]);

  await page.getByRole("button", { name: "Edit status In test" }).click();
  api.override["DELETE /statuses/in_test"] = () => refusal(409, "conflict", "Tasks still use this status.");
  await page.getByRole("button", { name: "Delete" }).click();
  await expect(page.getByRole("dialog").getByRole("alert")).toHaveText("Tasks still use this status.");
  api.override["PATCH /statuses/in_test"] = (request) => {
    expect(request.postDataJSON()).toEqual({ before_key: "in_review" });
    api.statuses = [api.statuses[0], api.statuses[1], inTest, api.statuses[2], api.statuses[4]];
    return { body: inTest };
  };
  await page.getByRole("button", { name: "Move left" }).click();
  await expect(page.getByTestId("board").getByRole("heading", { level: 2 })).toHaveText(["To do", "In progress", "In test", "In review", "Done"]);
});

test("staff cannot change statuses", async ({ page, open }) => {
  await open("/boards/b1", "staff", board);
  await expect(page.getByRole("region", { name: "Done" })).toBeVisible();
  await expect(page.getByRole("button", { name: /Add status|Edit status/ })).toHaveCount(0);
});
