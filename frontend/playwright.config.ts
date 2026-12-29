import { defineConfig } from "@playwright/test";

const PORT = 5187;

/** Browser tests of the production build in installed Chrome. The tests in e2e/live need a real API and have their own config. */
export default defineConfig({
  testDir: "e2e",
  testIgnore: "live/**",
  workers: 3,
  forbidOnly: !!process.env.CI,
  retries: 0,
  use: { baseURL: process.env.UI_URL ?? `http://localhost:${PORT}`, channel: "chrome", trace: "retain-on-failure" },
  webServer: process.env.UI_URL ? undefined : {
    command: `pnpm exec vite build && pnpm exec vite preview --port ${PORT} --strictPort`,
    url: `http://localhost:${PORT}`,
    reuseExistingServer: false,
  },
});
