import { expect, test, type Page } from "@playwright/test";

const PERSON = { status: 200, body: { email: "eve@example.com", full_name: "Eve Moneypenny" } };
const GONE = { status: 404, body: { error: { code: "not_found", message: "This invite is not valid or has expired." } } };

type Reply = { status: number; body: unknown } | "offline";

/** Opens an invite link with forced replies. Both reply functions get the number of the try, from 1. */
async function open(page: Page, preview: (attempt: number) => Reply, accept: (attempt: number) => Reply = () => GONE) {
  const tries = { preview: 0, accept: 0 };
  await page.route("**://localhost:80*/**", (route) => {
    const { pathname } = new URL(route.request().url());
    const reply = pathname === "/invites/preview" ? preview(++tries.preview)
      : pathname === "/invites/accept" ? accept(++tries.accept) : { status: 401, body: null };
    if (reply === "offline") return route.abort();
    const headers = { "access-control-allow-origin": new URL(route.request().frame().url()).origin, "access-control-allow-credentials": "true" };
    return route.fulfill({ status: reply.status, json: reply.body, headers });
  });
  await page.goto("/invite#secret-token");
  return tries;
}

/** Fills both password fields and double-clicks the button. */
async function choosePassword(page: Page) {
  await page.getByLabel(/^Password/).fill("correct horse battery");
  await page.getByLabel("Confirm password").fill("correct horse battery");
  await page.getByRole("button", { name: "Create account" }).dblclick();
}

test("recovers by itself when the link check fails once, and clears the token from the address bar", async ({ page }) => {
  await open(page, (attempt) => attempt === 1 ? "offline" : PERSON);
  await expect(page.getByLabel("Email")).toHaveValue("eve@example.com");
  expect(new URL(page.url()).hash).toBe("");
});

test("offers another try while the network is down, and still knows the link", async ({ page }) => {
  let down = true;
  await open(page, () => down ? "offline" : PERSON);
  await expect(page.getByRole("alert")).toContainText("did not respond", { timeout: 10_000 });
  down = false;
  await page.getByRole("button", { name: "Try again" }).click();
  await expect(page.getByLabel("Email")).toHaveValue("eve@example.com");
});

test("explains a link that is wrong, used or expired", async ({ page }) => {
  await open(page, () => GONE);
  await expect(page.getByRole("heading", { name: "This invite link does not work" })).toBeVisible();
});

for (const [name, first] of [["is lost", "offline"], ["cannot be read", { status: 201, body: null }]] as [string, Reply][]) {
  test(`says the account may exist when the first answer ${name} and the link is then used`, async ({ page }) => {
    const tries = await open(page, () => PERSON, (attempt) => attempt === 1 ? first : GONE);
    await page.getByLabel(/^Password/).fill("correct horse battery");
    await page.getByLabel("Confirm password").fill("correct horse battery");
    await page.getByRole("button", { name: "Create account" }).click();
    await expect(page.getByRole("alert")).toBeVisible();
    await page.waitForTimeout(1500);
    expect(tries.accept).toBe(1);
    await page.getByRole("button", { name: "Try again" }).click();
    await expect(page.getByRole("heading", { name: "Your account may already exist" })).toBeVisible();
    await page.getByRole("link", { name: "Go to sign in" }).click();
    await expect(page).toHaveURL(/\/login$/);
  });
}

test("points to sign in when the email already has an account", async ({ page }) => {
  const taken = { status: 409, body: { error: { code: "conflict", message: "A user with this email already exists." } } };
  await open(page, () => PERSON, () => taken);
  await choosePassword(page);
  await expect(page.getByRole("heading", { name: "Your account may already exist" })).toBeVisible();
});

test("keeps the form when the API refuses the password", async ({ page }) => {
  const refused = { status: 400, body: { error: { code: "validation_error", message: "Choose a longer password." } } };
  await open(page, () => PERSON, () => refused);
  await choosePassword(page);
  await expect(page.getByRole("alert")).toHaveText("Choose a longer password.");
  await expect(page.getByLabel(/^Password/)).toBeVisible();
});
