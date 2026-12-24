import { chromium } from "@playwright/test";
import assert from "node:assert/strict";
import { mkdir } from "node:fs/promises";
const base = "http://localhost:3300",
  cookie = process.env.DUOSLAV_STUDY_SMOKE_COOKIE;
assert(cookie, "Disposable cookie required");
assert(process.env.DUOSLAV_ASR_SMOKE_WAV, "Provide the generated local test WAV path");
const browser = await chromium.launch({
  headless: true,
  args: ["--use-fake-ui-for-media-stream", "--use-fake-device-for-media-stream", "--use-file-for-fake-audio-capture=" + process.env.DUOSLAV_ASR_SMOKE_WAV],
});
const context = await browser.newContext({ viewport: { width: 390, height: 844 } });
await context.addCookies([{ name: "lingo_session", value: cookie, url: base }]);
const page = await context.newPage();
const errors = [],
  models = [];
page.on("pageerror", (e) => errors.push(e.message));
page.on("request", (r) => {
  if (/huggingface|onnx|safetensors|kokoro\.worker/.test(r.url())) models.push(r.url());
});
await page.addInitScript(() => {
  window.__played = [];
  const play = HTMLMediaElement.prototype.play;
  HTMLMediaElement.prototype.play = function () {
    window.__played.push(this.src);
    window.__media = this;
    return play.call(this);
  };
});
const goto = async (path) => {
  await page.goto(base + path);
  await page.getByRole("heading", { level: 1 }).waitFor();
};
const fits = async () => assert.equal(await page.evaluate(() => document.documentElement.scrollWidth > innerWidth), false);
const pack = () =>
  page.evaluate(
    () =>
      new Promise((resolve, reject) => {
        const r = indexedDB.open("lingo-offline", 1);
        r.onsuccess = () => {
          const d = r.result,
            t = d.transaction("packages"),
            q = t.objectStore("packages").getAll();
          q.onsuccess = () => {
            resolve(q.result[0]);
            d.close();
          };
          q.onerror = () => reject(q.error);
        };
        r.onerror = () => reject(r.error);
      }),
  );
try {
  await mkdir("../generated/readiness/screenshots", { recursive: true });
  await goto("/listening");
  await fits();
  await page.screenshot({ path: "../generated/readiness/screenshots/listening-mobile.png" });
  await page.getByRole("button", { name: "Dinlemeye başla", exact: true }).click();
  await page.waitForURL("**/session/**");
  await page.waitForFunction(() => window.__media?.currentTime > 0);
  assert((await page.evaluate(() => window.__played.at(-1))).includes("/api/v1/audio/"));
  await page.getByRole("button", { name: "Yavaş dinle", exact: true }).first().click();
  await page.waitForFunction(() => window.__media?.playbackRate === 0.75 && window.__media?.preservesPitch);
  console.log("PASS listening playback");
  await goto("/dialogues");
  await fits();
  await page.getByRole("button", { name: "Başla", exact: true }).first().click();
  await page.waitForURL("**/session/**");
  const id = new URL(page.url()).pathname.split("/").at(-1),
    s = await (await context.request.get(base + "/api/v1/practice-sessions/" + id)).json();
  await page.getByText(s.questions[0].options[0], { exact: true }).click();
  await page.getByRole("button", { name: "Kontrol et", exact: true }).click();
  await page.getByRole("button", { name: "Türkçe dinle", exact: true }).waitFor();
  await page.getByText("İkisi de", { exact: true }).click();
  await page.getByRole("button", { name: "Русский dinle", exact: true }).waitFor();
  console.log("PASS dialogue feedback");
  await goto("/verbs");
  await page.getByRole("textbox").fill("read");
  await page.getByText("Past: I read it yesterday.", { exact: false }).waitFor();
  await fits();
  await goto("/lesson/83");
  const lesson = await (await context.request.get(base + "/api/v1/lessons/83")).json(),
    en = lesson.teaching.examples[0].en;
  await page
    .getByRole("button", { name: `“${en}” dinle`, exact: true })
    .first()
    .click();
  await page.waitForFunction(() => window.__media?.currentTime > 0);
  assert((await page.evaluate(() => window.__played.at(-1))).startsWith("blob:"));
  await page.getByRole("button", { name: "Kaydı başlat", exact: true }).click();
  await page.getByRole("button", { name: "Kaydı durdur", exact: true }).waitFor();
  await page.waitForTimeout(3600);
  await page.getByRole("button", { name: "Kaydı durdur", exact: true }).click();
  await page.getByRole("button", { name: "Kaydı kontrol et", exact: true }).click();
  await page.getByText("Tanınan metin", { exact: true }).waitFor({ timeout: 150000 });
  await page.getByText(/Good morning,? how are you\?/i).waitFor();
  console.log("PASS local microphone transcription");
  await page.getByRole("button", { name: "Dersi indir", exact: true }).click();
  await page.getByRole("button", { name: "İndirildi", exact: true }).waitFor({ timeout: 30000 });
  await goto("/offline");
  await page.getByRole("button", { name: "Aç", exact: true }).first().waitFor();
  await context.setOffline(true);
  await page.reload();
  await page.getByRole("button", { name: "Aç", exact: true }).first().click();
  let p = await pack();
  const q = p.session.questions.find((q) => !p.session.answeredQuestionIds.includes(q.id));
  if (q.options?.length) await page.getByText(q.options[0], { exact: true }).click();
  else await page.getByRole("textbox").fill("synthetic offline answer");
  await page.getByRole("button", { name: "Kaydet ve devam et", exact: true }).click();
  p = await pack();
  assert.equal(p.answers.length, 1);
  assert.equal(p.answers[0].feedback, undefined);
  await context.clearCookies();
  await context.setOffline(false);
  await page.reload();
  await page.getByRole("button", { name: "Aç", exact: true }).first().waitFor();
  assert.equal((await pack()).answers.length, 1, "Session expiry must preserve pending work");
  await context.addCookies([{ name: "lingo_session", value: cookie, url: base }]);
  await page.reload();
  await page.getByRole("button", { name: "Aç", exact: true }).first().click();
  await page.getByRole("button", { name: "Şimdi eşitle", exact: true }).click();
  for (let i = 0; i < 40; i++) {
    p = await pack();
    if (p.answers[0].feedback) break;
    await page.waitForTimeout(250);
  }
  assert(p.answers[0].feedback, "Offline answer must receive real server feedback");
  const before = await (await context.request.get(base + "/api/v1/progress")).json();
  await page.getByRole("button", { name: "Şimdi eşitle", exact: true }).click();
  await page.waitForTimeout(500);
  const after = await (await context.request.get(base + "/api/v1/progress")).json();
  assert.equal(after.xp, before.xp, "A replay must not award duplicate XP");
  await goto("/lesson/skills-c2-weighing-evidence");
  await page.getByText("İkisi de", { exact: true }).click();
  await fits();
  await page.screenshot({ path: "../generated/readiness/screenshots/c2-mobile.png" });
  await page.setViewportSize({ width: 1280, height: 900 });
  await goto("/dialogues");
  await fits();
  await page.screenshot({ path: "../generated/readiness/screenshots/dialogues-desktop.png" });
  assert.deepEqual(errors, []);
  assert.deepEqual(models, []);
  console.log(
    "PASS: real ready audio and pitch-preserving slow playback, dialogue grading/translations, verbs, local microphone ASR, offline reload/expired-session preservation/idempotent sync, C2, mobile/desktop; no browser speech model.",
  );
} finally {
  await browser.close();
}
