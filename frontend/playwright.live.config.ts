import { defineConfig } from "@playwright/test";

/** Runs the tests that use a real API. Set LIVE_UI_URL and LIVE_API_URL to a stack with an empty database. */
export default defineConfig({
  testDir: "e2e/live",
  workers: 1,
  timeout: 60_000,
  expect: { timeout: 7_000 },
  use: { baseURL: process.env.LIVE_UI_URL, channel: "chrome", viewport: { width: 1280, height: 800 }, screenshot: "only-on-failure" },
});
