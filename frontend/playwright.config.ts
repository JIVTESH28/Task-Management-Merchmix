import { defineConfig } from "@playwright/test";

const PORT = 5177;

/** Browser tests in installed Chrome. The files in e2e/live need a real API and run only with LIVE_API=1. */
export default defineConfig({
  testDir: "e2e",
  testIgnore: process.env.LIVE_API ? [] : "live/**",
  workers: 3,
  forbidOnly: !!process.env.CI,
  retries: 0,
  use: { baseURL: process.env.UI_URL ?? `http://localhost:${PORT}`, channel: "chrome", trace: "retain-on-failure" },
  webServer: process.env.UI_URL ? undefined : {
    command: `pnpm exec vite --port ${PORT} --strictPort`,
    url: `http://localhost:${PORT}`,
    reuseExistingServer: false,
  },
});
