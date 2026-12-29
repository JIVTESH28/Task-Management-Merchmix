import type { Locator, Page } from "@playwright/test";
import { expect, task, test, type FakeApi } from "./fakeApi";

const LONG = "Prepare the quarterly budget with a very long title that has to wrap somewhere";

/** Fills the fake API with a task that is hard to fit. */
const crowded = (api: FakeApi) => {
  api.tasks = [task("a", LONG, { due_date: "2020-01-01", priority: "high", assigned_to_name: "James Bond", subtask_count: 3, subtasks_done: 1 }), task("b", "Unbreakable".repeat(12))];
};

/** Checks that an element is fully on screen and that nothing covers its corners. */
async function expectFullyVisible(page: Page, target: Locator) {
  const { width, height } = page.viewportSize()!;
  const box = (await target.boundingBox())!;
  expect(box.x).toBeGreaterThanOrEqual(0);
  expect(box.y).toBeGreaterThanOrEqual(0);
  expect(box.x + box.width).toBeLessThanOrEqual(width);
  expect(box.y + box.height).toBeLessThanOrEqual(height);
  const covered = await target.evaluate((element) => {
    const { left, right, top, bottom } = element.getBoundingClientRect();
    return [[left + 15, top + 15], [right - 15, bottom - 15]].some(([x, y]) => !element.contains(document.elementFromPoint(x, y)));
  });
  expect(covered).toBe(false);
}

for (const width of [1200, 700, 375]) {
  test(`no sideways page scroll at ${width} pixels`, async ({ page, open }) => {
    await page.setViewportSize({ width, height: 800 });
    await open("/my-tasks", "admin", crowded);
    for (const path of ["/login", "/my-tasks", "/tasks", "/boards/b1", "/boards/b1?view=table", "/boards/b1/task/a", "/nowhere"]) {
      await page.goto(path);
      await expect(page.locator("main").locator("h1, h2").first()).toBeVisible();
      await page.waitForLoadState("networkidle");
      const extra = await page.evaluate(() => {
        const main = document.querySelector("main")!.parentElement!;
        return Math.max(document.documentElement.scrollWidth - innerWidth, main.scrollWidth - main.clientWidth);
      });
      expect(extra, path).toBeLessThanOrEqual(0);
      await page.screenshot({ path: `test-results/look/${width}-${path.replace(/\W+/g, "_")}.png` });
    }
  });

  test(`dropdowns are never cut off at ${width} pixels`, async ({ page, open }) => {
    await page.setViewportSize({ width, height: 560 });
    await open("/my-tasks", "admin", crowded);
    await page.getByRole("button", { name: /^Status of Unbreakable/ }).click();
    await expectFullyVisible(page, page.getByRole("listbox"));
    await page.keyboard.press("Escape");
    await page.getByRole("button", { name: "New task" }).click();
    await page.getByRole("button", { name: "Priority: Medium" }).click();
    await expectFullyVisible(page, page.getByRole("listbox"));
    await page.getByRole("option", { name: "High" }).click();
    await expect(page.getByRole("button", { name: "Priority: High" })).toBeFocused();
    await page.keyboard.press("ArrowDown");
    await page.keyboard.press("Escape");
    await expect(page.getByRole("dialog")).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(page.getByRole("dialog")).toBeHidden();
  });
}
