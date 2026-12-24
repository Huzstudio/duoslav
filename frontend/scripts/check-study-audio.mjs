import { chromium } from "@playwright/test";
import assert from "node:assert/strict";
import { mkdir, writeFile } from "node:fs/promises";
// Run against a loopback real-API app and a disposable synthetic test account.
const base = new URL(process.env.DUOSLAV_STUDY_SMOKE_URL ?? "http://localhost:3300");
assert(["localhost", "127.0.0.1"].includes(base.hostname));
const cookie = process.env.DUOSLAV_STUDY_SMOKE_COOKIE;
assert(cookie, "Provide the disposable test account session in DUOSLAV_STUDY_SMOKE_COOKIE");
const output = new URL("../test-results/study-audio/", import.meta.url).pathname;
const browser = await chromium.launch({ headless: true });
try {
  const context = await browser.newContext({ viewport: { width: 390, height: 844 } });
  await context.addCookies([{ name: "lingo_session", value: cookie, url: base.origin }]);
  const page = await context.newPage();
  const errors = [];
  page.on("pageerror", (e) => errors.push(e.message));
  await page.addInitScript(() => {
    window.__played = [];
    const play = HTMLMediaElement.prototype.play;
    HTMLMediaElement.prototype.play = function () {
      window.__played.push(this.src);
      return play.call(this);
    };
  });
  await mkdir(output, { recursive: true });
  let ready = false;
  for (let i = 0; i < 60; i++) {
    try {
      const response = await context.request.get(new URL("/api/v1/health/ready", base).href, { timeout: 1000 });
      if (response.ok()) {
        ready = true;
        break;
      }
    } catch {}
    await new Promise((resolve) => setTimeout(resolve, 250));
  }
  assert(ready, "Wait for the local API to be ready before the smoke check");
  await page.goto(new URL("/lesson/83", base).href);
  await page.getByRole("heading", { level: 1 }).waitFor();
  await page.getByText("İkisi de", { exact: true }).click();
  await page.getByText("Привет! Я Элиф.", { exact: false }).waitFor();
  assert.equal(await page.evaluate(() => document.documentElement.scrollWidth > innerWidth), false);
  const plays = page.getByRole("button", { name: "Türkçe dinle", exact: true });
  console.log("turkish-buttons", await plays.count());
  const request = page.waitForResponse((r) => /\/api\/v1\/audio\/[a-f0-9]{64}\.mp3/.test(r.url()));
  await plays.first().click();
  const response = await request;
  assert([200, 206].includes(response.status()));
  const bytes = await response.body();
  await writeFile(`${output}/turkish.mp3`, bytes);
  assert(bytes.length > 100);
  assert(response.headers()["content-type"].includes("audio/mpeg"));
  await page.getByRole("button", { name: "Durdur", exact: true }).first().click();
  const rus = page.waitForResponse((r) => /\/api\/v1\/audio\/[a-f0-9]{64}\.mp3/.test(r.url()));
  await page.getByRole("button", { name: "Русский yavaş dinle", exact: true }).first().click();
  const ru = await rus;
  assert([200, 206].includes(ru.status()));
  await writeFile(`${output}/russian-slow.mp3`, await ru.body());
  await page.screenshot({ path: `${output}/mobile-top.png` });
  await page.getByText("Herkese günaydın.", { exact: true }).scrollIntoViewIfNeeded();
  await page.screenshot({ path: `${output}/mobile-example.png` });
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.screenshot({ path: `${output}/desktop-example.png` });
  await page.goto(new URL("/lesson/skills-a1-new-neighbour", base).href);
  await page.getByRole("heading", { level: 1 }).waitFor();
  await page.getByText("İkisi de", { exact: true }).click();
  await page.getByText("Deniz, Bristol", { exact: false }).scrollIntoViewIfNeeded();
  await page.screenshot({ path: `${output}/reading-both.png` });
  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto(new URL("/lesson/skills-c1-collocation-precision", base).href);
  await page.getByRole("heading", { level: 1 }).waitFor();
  await page.getByText("İkisi de", { exact: true }).click();
  const reading = page.getByText("Bir çevirmen, farklı ülkelerden", { exact: false });
  await reading.scrollIntoViewIfNeeded();
  await page.getByText("Переводчица редактирует", { exact: false }).waitFor();
  assert.equal(await page.evaluate(() => document.documentElement.scrollWidth > innerWidth), false);
  await page.screenshot({ path: `${output}/c1-reading-both-mobile.png` });
  await page.goto(new URL("/lesson/179", base).href);
  const separator = page.getByText("—", { exact: true });
  await separator.waitFor();
  assert.equal(await separator.locator("..").getByRole("button").count(), 0, "Formatting separators have no speech/missing-translation controls");
  await page.goto(new URL("/vocabulary/L0-1", base).href);
  await page.getByText("İkisi de", { exact: true }).click();
  await page.getByRole("button", { name: "Türkçe dinle", exact: true }).first().waitFor();
  await page.screenshot({ path: `${output}/vocabulary-both.png` });
  assert.equal(await page.evaluate(() => document.documentElement.scrollWidth > innerWidth), false);
  assert.deepEqual(errors, []);
  console.log("PASS real API bilingual teaching, both languages, normal/slow MP3, reading, vocabulary and viewport checks");
} finally {
  await browser.close();
}
