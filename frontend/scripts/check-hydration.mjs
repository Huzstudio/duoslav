import { chromium } from "@playwright/test";
import assert from "node:assert/strict";

// Exercise fresh production documents: an occasional head/body metadata race
// was invisible in development and in a single successful navigation.
const base = new URL(process.env.DUOSLAV_STUDY_SMOKE_URL ?? "http://localhost:3300");
assert(["localhost", "127.0.0.1"].includes(base.hostname), "Use a disposable loopback API/account");
const cookie = process.env.DUOSLAV_STUDY_SMOKE_COOKIE;
assert(cookie, "Provide the disposable test account session");
const browser = await chromium.launch({ headless: true });
try {
  for (let i = 0; i < 40; i++) {
    const context = await browser.newContext({
      viewport: i < 20 ? { width: 390, height: 844 } : { width: 1280, height: 900 },
      colorScheme: i % 2 ? "dark" : "light",
    });
    try {
      await context.addCookies([{ name: "lingo_session", value: cookie, url: base.origin }]);
      const page = await context.newPage();
      const errors = [];
      page.on("pageerror", (error) => errors.push(error.message));
      await page.goto(new URL("/lesson/83", base).href);
      await page.getByRole("heading", { level: 1 }).waitFor();
      assert.equal(new URL(page.url()).pathname, "/lesson/83", "Require the authenticated lesson");
      await page.waitForTimeout(500);
      assert.deepEqual(errors, [], `Fresh document ${i + 1}`);
      assert.equal(await page.evaluate(() => document.documentElement.scrollWidth > innerWidth), false);
    } finally {
      await context.close();
    }
  }
  console.log("PASS: 40 fresh production documents, mobile/desktop and light/dark system preferences, no hydration/runtime errors");
} finally {
  await browser.close();
}
