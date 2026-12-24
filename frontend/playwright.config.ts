import { defineConfig, devices } from "@playwright/test";

/**
 * End-to-end tests against the REAL Rust backend (never fixture mode). Start the backend with
 * a disposable `_test` database and `APP_BASE_URL` equal to DUOSLAV_E2E_BASE_URL, then run the
 * frontend with `DUOSLAV_API_PROXY` pointing at it. See docs/FRONTEND_STATUS.md for the commands.
 */
const baseURL = process.env.DUOSLAV_E2E_BASE_URL ?? "http://localhost:3300";

export default defineConfig({
  testDir: "e2e",
  fullyParallel: false,
  workers: 1,
  retries: 0,
  timeout: 60_000,
  expect: { timeout: 10_000 },
  reporter: [["list"]],
  use: { baseURL, locale: "tr-TR", timezoneId: "Europe/Istanbul", trace: "retain-on-failure" },
  projects: [
    { name: "desktop", use: { ...devices["Desktop Chrome"] } },
    { name: "mobile", use: { ...devices["Pixel 7"] }, grep: /@mobile/ },
  ],
});
