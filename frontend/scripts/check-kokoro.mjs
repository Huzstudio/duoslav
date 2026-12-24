import { chromium } from "@playwright/test";
import { mkdir, writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import assert from "node:assert/strict";

// Run only against a development fixture server; no real user account or API is mutated.
const base = new URL(process.env.DUOSLAV_KOKORO_SMOKE_URL ?? "http://localhost:3300");
assert(["localhost", "127.0.0.1"].includes(base.hostname), "Use a loopback development server");
const output = resolve("test-results/kokoro-smoke");
const browser = await chromium.launch({ headless: true, args: ["--autoplay-policy=no-user-gesture-required"] });
const context = await browser.newContext({ viewport: { width: 390, height: 844 } });
const page = await context.newPage();
page.on("console", (m) => {
  if (m.type() === "error" || m.type() === "warning") console.log("browser", m.type(), m.text().slice(0, 500));
});
const pageErrors = [];
page.on("pageerror", (e) => {
  pageErrors.push(e.message);
  console.log("pageerror", e.message);
});
page.on("requestfailed", (r) => console.log("requestfailed", r.url(), r.failure()?.errorText));
page.on("response", (r) => {
  if (r.url().includes(".onnx") || r.url().includes(".wasm")) console.log("model-resource", r.status(), r.url().slice(0, 150));
});
await page.addInitScript(() => {
  const key = "lingo.dev-fixtures.v1";
  if (!localStorage.getItem(key))
    localStorage.setItem(
      key,
      JSON.stringify({
        user: {
          id: "kokoro-smoke",
          email: "test@example.invalid",
          displayName: "Test",
          emailVerified: true,
          roles: ["learner"],
          onboarded: true,
          createdAt: new Date().toISOString(),
          preferences: {
            interfaceLocale: "tr",
            englishVariant: "us",
            timezone: "Europe/Istanbul",
            dailyGoalXp: 30,
            studyMinutes: 10,
            goal: "daily",
            theme: "light",
            soundEffects: false,
            reduceMotion: true,
            reminders: false,
            slowAudio: false,
          },
        },
      }),
    );
  window.__played = [];
  const play = HTMLMediaElement.prototype.play;
  HTMLMediaElement.prototype.play = function () {
    window.__played.push(this.src);
    return play.call(this);
  };
});
try {
  await page.goto(new URL("/lesson/83", base).href);
  await page.getByText(/Geliştirme verisi modu/).waitFor();
  await page.getByRole("heading", { level: 1 }).waitFor();
  console.log("lesson", await page.getByRole("heading", { level: 1 }).innerText());
  const listen = page.getByRole("button", { name: /dinle$/ }).first();
  console.log("listen-buttons", await page.getByRole("button", { name: /dinle$/ }).count());
  await mkdir(output, { recursive: true });
  await page.screenshot({ path: `${output}/mobile.png`, fullPage: true });
  await page.screenshot({ path: `${output}/mobile-viewport.png` });
  assert.equal(await page.evaluate(() => document.documentElement.scrollWidth > innerWidth), false, "Mobile layout must not overflow horizontally");
  await listen.click();
  await page.waitForFunction(
    () => window.__played.length > 0 || Array.from(document.querySelectorAll('[role="alert"]')).some((el) => el.textContent.trim()),
    {},
    { timeout: 180000 },
  );
  console.log("status", await page.locator('[role="status"]').allTextContents());
  console.log("alerts", await page.locator('[role="alert"]').allTextContents());
  const result = await page.evaluate(async () => {
    const url = window.__played.at(-1);
    if (!url) return null;
    const blob = await (await fetch(url)).blob();
    const data = await blob.arrayBuffer();
    const v = new DataView(data);
    let energy = 0;
    for (let i = 44; i < data.byteLength; i += 2) energy += Math.abs(v.getInt16(i, true));
    return {
      type: blob.type,
      bytes: data.byteLength,
      sampleRate: v.getUint32(24, true),
      energy,
    };
  });
  console.log("generated-audio", result);
  const normalDuration = (result.bytes - 44) / 48000;
  if (!result || result.energy === 0) throw new Error("Real Kokoro inference did not produce audible WAV samples");
  await page.screenshot({ path: `${output}/mobile-playing.png`, fullPage: true });
  for (const [name, accent, slow, index] of [
    ["us-slow", "us", true, 0],
    ["uk-normal", "uk", false, 0],
    ["uk-secondary", "uk", false, 5],
    ["us-secondary", "us", false, 5],
  ]) {
    await page.evaluate(
      ({ accent, slow }) => {
        const key = "lingo.dev-fixtures.v1";
        const state = JSON.parse(localStorage.getItem(key));
        state.user.preferences.englishVariant = accent;
        state.user.preferences.slowAudio = slow;
        localStorage.setItem(key, JSON.stringify(state));
      },
      { accent, slow },
    );
    await page.reload();
    await page.getByRole("heading", { level: 1 }).waitFor();
    await page
      .getByRole("button", { name: /dinle$/ })
      .nth(index)
      .click();
    await page.waitForFunction(() => window.__played.length > 0, {}, { timeout: 180000 });
    const clip = await page.evaluate(async () => {
      const blob = await (await fetch(window.__played.at(-1))).blob();
      return Array.from(new Uint8Array(await blob.arrayBuffer()));
    });
    await writeFile(`${output}/${name}.wav`, Buffer.from(clip));
    assert(clip.length > 44);
    const data = new DataView(Uint8Array.from(clip).buffer);
    assert.equal(data.getUint32(24, true), 24000);
    let energy = 0;
    for (let i = 44; i < data.byteLength; i += 2) energy += Math.abs(data.getInt16(i, true));
    assert(energy > 0, "Generated voice must contain non-silent samples");
    const duration = (clip.length - 44) / 48000;
    if (name === "us-slow") assert(duration > normalDuration, "Slow speech must be longer than normal speech");
    console.log("voice-check", name, "wav-bytes", clip.length, "duration-seconds", duration);
  }

  await page.setViewportSize({ width: 1280, height: 900 });
  await page.screenshot({ path: `${output}/desktop.png`, fullPage: true });
  await page.screenshot({ path: `${output}/desktop-viewport.png` });
  assert.deepEqual(pageErrors, [], "Browser runtime must have no uncaught errors");
} finally {
  await browser.close();
}
