import { expect, refusal, task, test, type FakeApi } from "./fakeApi";

/** Fills the fake API with three tasks. */
const threeTasks = (api: FakeApi) => { api.tasks = [task("a", "First"), task("b", "Second"), task("c", "Third")]; };

test("assigns the selected tasks to a person, once", async ({ page, open }) => {
  const api = await open("/tasks", "admin", threeTasks);
  await page.getByRole("checkbox", { name: "Select First" }).check();
  await page.getByRole("checkbox", { name: "Select Third" }).check();
  await page.getByRole("button", { name: /^Assign to/ }).click();
  await page.getByRole("option", { name: "James Bond" }).click();
  await page.getByRole("button", { name: "Assign", exact: true }).dblclick();
  await expect(page.getByText("2 tasks assigned")).toBeVisible();
  await expect(page.getByRole("cell", { name: "James Bond" })).toHaveCount(2);
  expect(api.count("POST /tasks/assign")).toBe(1);
});

test("a staff member gets the API's refusal, which goes away on another page", async ({ page, open }) => {
  const api = await open("/my-tasks", "staff", (fake) => {
    threeTasks(fake);
    fake.override["POST /tasks"] = () => refusal(403, "forbidden", "Only admins can create tasks.");
  });
  await page.getByRole("button", { name: "New task" }).click();
  await expect(page.getByText("You cannot create tasks")).toBeVisible();
  await expect(page.getByText("Only admins can create tasks.")).toBeVisible();
  expect(api.count("POST /tasks")).toBe(1);
  await page.getByRole("link", { name: "Board" }).click();
  await expect(page.getByText("You cannot create tasks")).toBeHidden();
});

test("shows loading, then an error with a working retry, then the tasks", async ({ page, open }) => {
  const api = await open("/my-tasks", "staff", (fake) => {
    threeTasks(fake);
    fake.override["GET /tasks/view-my-tasks"] = () => ({ ...refusal(500, "internal", "Broken."), delay: 300 });
  });
  await expect(page.getByRole("status", { name: "Loading your tasks" })).toBeVisible();
  await expect(page.getByText("Something went wrong")).toBeVisible();
  api.override = {};
  await page.getByRole("button", { name: "Try again" }).click();
  await expect(page.getByRole("link", { name: "Second" })).toBeVisible();
});

test("a failed status change goes back and can be tried again", async ({ page, open }) => {
  const api = await open("/my-tasks", "staff", threeTasks);
  api.override["PATCH /tasks/a"] = () => "offline";
  await page.getByRole("button", { name: "Status of First: To do" }).click();
  await page.getByRole("option", { name: "In review" }).click();
  await expect(page.getByText("The status was not changed")).toBeVisible();
  await expect(page.getByRole("button", { name: "Status of First: To do" })).toBeVisible();
  api.override["PATCH /tasks/a"] = () => {
    api.tasks = api.tasks.map((item) => (item.id === "a" ? { ...item, status: "in_review" } : item));
    return { body: api.tasks[0] };
  };
  await page.getByRole("button", { name: "Try again" }).click();
  await expect(page.getByRole("button", { name: "Status of First: In review" })).toBeVisible();
});

test("warns about an open blocker but still finishes the task", async ({ page, open }) => {
  const blocker = { id: "b", title: "Second", status: "todo", assigned_to_name: null, due_date: null };
  await open("/my-tasks", "staff", (api) => {
    threeTasks(api);
    const detail = () => ({ body: { task: api.tasks[0], parent: null, subtasks: [], links: [{ id: "l", relation: "blocked_by", task: blocker }] } });
    api.override["GET /tasks/a"] = detail;
    api.override["PATCH /tasks/a"] = () => {
      api.tasks[0] = { ...api.tasks[0], status: "done" };
      return { body: api.tasks[0] };
    };
  });
  await page.getByRole("button", { name: "Status of First: To do" }).click();
  await page.getByRole("option", { name: "Done" }).click();
  await expect(page.getByText("Finished with 1 open blocker")).toBeVisible();
  await expect(page.getByRole("button", { name: "Status of First: Done" })).toBeVisible();
});

test("unknown pages and admin pages are explained", async ({ page, open }) => {
  await open("/nowhere", "staff");
  await expect(page.getByText("This page does not exist")).toBeVisible();
  await page.goto("/teams");
  await expect(page.getByText("Only admins can open this page")).toBeVisible();
  await expect(page.getByRole("link", { name: "Teams" })).toBeHidden();
});
