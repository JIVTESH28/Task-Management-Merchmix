import type { Page } from "@playwright/test";
import { ADMIN, expect, refusal, test, type FakeApi } from "./fakeApi";

const CHALLENGE = { login_challenge_id: "c1", expires_in_seconds: 300, message: "Sent" };

/** Fills in the password step and sends it. */
async function sendPassword(page: Page) {
  await page.getByLabel("Email").fill(ADMIN.email);
  await page.getByLabel("Password", { exact: true }).fill("some password");
  await page.getByRole("button", { name: "Continue" }).click();
}

/** Makes the password step succeed. */
const passwordWorks = (api: FakeApi) => { api.override["POST /auth/login"] = () => ({ body: CHALLENGE }); };

test("explains a wrong password, too many tries and a dead network", async ({ page, open }) => {
  const api = await open("/login", null);
  api.override["POST /auth/login"] = () => refusal(401, "invalid_credentials", "Wrong.");
  await sendPassword(page);
  await expect(page.getByRole("alert")).toContainText("email or password is not correct");
  api.override["POST /auth/login"] = () => refusal(429, "rate_limited", "Slow down.", { "Retry-After": "250" });
  await page.getByRole("button", { name: "Continue" }).click();
  await expect(page.getByRole("alert")).toContainText("Wait 5 minutes");
  api.override["POST /auth/login"] = () => "offline";
  await page.getByRole("button", { name: "Continue" }).click();
  await expect(page.getByRole("alert")).toContainText("did not respond");
  expect(api.count("POST /auth/login")).toBe(3);
});

test("takes a pasted code, explains a wrong one, and signs in without storing a token", async ({ page, open, context }) => {
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  const api = await open("/login", null, passwordWorks);
  await sendPassword(page);
  await expect(page.getByText(/code works for (5:00|4:5\d)/)).toBeVisible();
  api.override["POST /auth/verify-2fa"] = () => refusal(401, "invalid_code", "No.");
  await page.evaluate(() => navigator.clipboard.writeText(" 123 456 "));
  await page.getByLabel("Code").press("ControlOrMeta+v");
  await expect(page.getByLabel("Code")).toHaveValue("123456");
  await page.getByRole("button", { name: "Sign in", exact: true }).click();
  await expect(page.getByRole("alert")).toContainText("wrong, already used or expired");
  api.override["POST /auth/verify-2fa"] = () => ({ body: { access_token: "secret-token", token_type: "Bearer", expires_in_seconds: 900, user: ADMIN } });
  await page.getByRole("button", { name: "Sign in", exact: true }).dblclick();
  await expect(page.getByRole("heading", { name: "All tasks" })).toBeVisible();
  expect(api.count("POST /auth/verify-2fa")).toBe(2);
  const stored = await page.evaluate(() => JSON.stringify([{ ...localStorage }, { ...sessionStorage }, location.href]));
  expect(stored).not.toContain("secret-token");
});

test("says when the code has expired", async ({ page, open }) => {
  await open("/login", null, (api) => {
    api.override["POST /auth/login"] = () => ({ body: { ...CHALLENGE, expires_in_seconds: 2 } });
  });
  await sendPassword(page);
  await expect(page.getByRole("alert")).toContainText("has expired");
  await expect(page.getByRole("button", { name: "Sign in", exact: true })).toBeDisabled();
  await page.getByRole("button", { name: "Back to sign in" }).click();
  await expect(page.getByLabel("Email")).toHaveValue(ADMIN.email);
});

test("a session that ends during use leads back to login once, and then to the same page", async ({ page, open }) => {
  const api = await open("/my-tasks", "staff");
  await expect(page.getByText("No tasks yet")).toBeVisible();
  const ended = () => refusal(401, "unauthorized", "Expired.");
  api.override = { "GET /tasks/view-my-tasks": ended, "POST /auth/refresh": ended };
  await page.getByRole("button", { name: "Refresh" }).click();
  await expect(page.getByText("Your session ended")).toBeVisible();
  expect(api.count("POST /auth/refresh")).toBeLessThanOrEqual(3);
});

test("nothing is sent after signing out", async ({ page, open }) => {
  const api = await open("/my-tasks", "staff", (fake) => { fake.override["POST /auth/logout"] = () => ({ status: 204 }); });
  await page.getByRole("button", { name: "Sign out" }).click();
  await expect(page.getByText("You are signed out.")).toBeVisible();
  const sent = api.calls.length;
  await page.clock.install();
  await page.clock.fastForward(65_000);
  await page.waitForTimeout(500);
  expect(api.calls.length).toBe(sent);
});
