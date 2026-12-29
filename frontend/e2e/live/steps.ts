import { expect, type Page } from "@playwright/test";

export const API = process.env.LIVE_API_URL;
export const ADMIN = { email: "admin@example.com", password: "Admin@12345" };
export const BOND = { email: "jamesbond@example.com", password: "Bond@12345" };

/** Signs in through both steps. The code comes from the development email log. */
export async function signIn(page: Page, { email, password }: typeof ADMIN) {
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
export async function choose(page: Page, label: string, option: string) {
  await page.getByRole("button", { name: new RegExp(`^${label}: `) }).click();
  await page.getByRole("option", { name: option }).click();
}
