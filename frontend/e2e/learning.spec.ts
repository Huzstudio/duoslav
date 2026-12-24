import { expect, test, type Request } from "@playwright/test";
import { answerCount, answerKey, closeDb, createLearner, expireSessions, signIn, userRow } from "./support/backend";
import { currentQuestionId, enterAnswer, playToEnd } from "./support/lesson";

// Every test talks to the real Rust backend through the Next.js /api/v1 proxy.
test.afterAll(closeDb);

const answerBodies = (reqs: Request[]) => reqs.filter((r) => r.method() === "POST" && /\/answers$/.test(r.url())).map((r) => r.postDataJSON());

test("the app runs against the real API, not development fixtures", async ({ page }) => {
  const res = await page.request.get("/api/v1/health/ready");
  expect(await res.json()).toEqual({ status: "ready" });
  await page.goto("/login");
  await expect(page.getByText(/fixture/i)).toHaveCount(0);
  expect(await page.evaluate(() => localStorage.getItem("lingo.dev-fixtures.v1"))).toBeNull();
});

test("sign-out revokes the session and an expired session returns to login", async ({ page, context, baseURL }) => {
  const learner = await createLearner();
  await signIn(context, baseURL!, learner);
  await page.goto("/home");
  await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
  const logout = page.waitForResponse((r) => r.url().endsWith("/api/v1/auth/logout"));
  await page.getByRole("button", { name: "Çıkış yap" }).click();
  expect((await logout).status()).toBe(200);
  await expect(page).toHaveURL(/\/login/);
  await page.goto("/home");
  await expect(page).toHaveURL(/\/login/);

  await signIn(context, baseURL!, learner);
  await page.goto("/learn");
  await expect(page.getByRole("heading", { name: "Öğrenme yolu" })).toBeVisible();
  await expireSessions(learner.id);
  await page.goto("/progress");
  await expect(page).toHaveURL(/\/login/);
});

test("onboarding is completed on the backend and survives a new session", async ({ page, context, baseURL }) => {
  const learner = await createLearner("tr", { onboarded: false });
  await signIn(context, baseURL!, learner);
  await page.goto("/home");
  await expect(page).toHaveURL(/\/onboarding/);
  for (let i = 0; i < 3; i++) {
    await page.getByRole("radio").first().click();
    await page.getByRole("button", { name: "Devam et" }).click();
  }
  await page.getByRole("radio").first().click();
  const done = page.waitForRequest((r) => r.url().endsWith("/api/v1/onboarding/complete"));
  await page.getByRole("button", { name: "Başlayalım" }).click();
  expect((await done).postDataJSON()).toMatchObject({ start: "beginning", timezone: "Europe/Istanbul" });
  await expect(page).toHaveURL(/\/home/);
  expect((await userRow(learner.id))?.onboarded).toBe(true);
  // A fresh browser (no local state) is not sent back to onboarding.
  await context.clearCookies();
  await signIn(context, baseURL!, learner);
  await page.evaluate(() => localStorage.clear());
  await page.goto("/home");
  await expect(page).toHaveURL(/\/home/);
});

test("explanation → questions → backend assessment → results, keeping the learner's text", async ({ page, context, baseURL }) => {
  const learner = await createLearner();
  await signIn(context, baseURL!, learner);
  const key = await answerKey("83");
  const requests: Request[] = [];
  page.on("request", (r) => requests.push(r));

  await page.goto("/lesson/83");
  await expect(page.getByRole("heading", { level: 1, name: /Selamlaşma/ })).toBeVisible();
  // Teaching material from the backend projection.
  for (const section of ["Yapı", "Örnekler", "Gerçek hayattan", "Kelimeler", "Sık yapılan hatalar"])
    await expect(page.getByRole("heading", { name: section, exact: true })).toBeVisible();
  // Activities that cannot be assessed are listed, not silently dropped.
  await expect(page.getByRole("heading", { name: "Henüz yapılamayan etkinlikler" })).toBeVisible();
  await expect(page.getByText("Dikte", { exact: true })).toBeVisible();
  await expect(page.getByText("Serbest yazma", { exact: true })).toBeVisible();
  expect(requests.some((r) => r.method() === "POST")).toBe(false);

  const start = page.waitForRequest((r) => r.method() === "POST" && r.url().endsWith("/lessons/83/sessions"));
  await page.getByRole("button", { name: "Alıştırmalara başla" }).click();
  expect((await start).postDataJSON()).toMatchObject({ locale: "tr" });

  // First question answered wrongly on purpose; the backend decides.
  const firstId = await currentQuestionId(page);
  const first = key.find((q) => q.id === firstId)!;
  await enterAnswer(
    page,
    first,
    first.options.find((o) => !first.answers.includes(o))!,
  );
  await page.getByRole("button", { name: "Kontrol et" }).click();
  await expect(page.getByRole("status").filter({ hasText: "Yanlış" })).toBeVisible();
  await page.getByRole("button", { name: "Devam" }).click();

  // "im fine, thanks" is accepted; the submitted text is preserved and the canonical form shown.
  const ids = await playToEnd(page, key, { "83-15": "im fine, thanks" });
  expect(ids).toContain("83-15");
  const accepted = answerBodies(requests).find((b) => b.question_id === "83-15");
  expect(accepted.value).toBe("im fine, thanks");

  await expect(page.getByText(/2 etkinlik henüz kullanılamadığı için/)).toBeVisible();
  await expect(page.getByRole("heading", { name: "Ders tamamlandı!" })).toBeVisible();
  expect(await answerCount(learner.id)).toBe(15);
});

test("accepted spelling guidance shows both the learner's text and the canonical form", async ({ page, context, baseURL }) => {
  const learner = await createLearner();
  await signIn(context, baseURL!, learner);
  const key = await answerKey("83");
  await page.goto("/lesson/83");
  await page.getByRole("button", { name: "Alıştırmalara başla" }).click();
  for (;;) {
    const id = await currentQuestionId(page);
    const q = key.find((x) => x.id === id)!;
    await enterAnswer(page, q, id === "83-15" ? "im fine, thanks" : q.answers[0]!);
    await page.getByRole("button", { name: "Kontrol et" }).click();
    if (id === "83-15") break;
    await page.getByRole("button", { name: /^(Devam|Dersi bitir)$/ }).click();
  }
  const panel = page.locator('section[aria-labelledby="feedback-title"]');
  await expect(panel.getByRole("status")).toHaveText("Doğru!");
  await expect(panel).toContainText("im fine, thanks");
  await expect(panel).toContainText("I'm fine, thanks.");
});

test("reload resumes the server session and another device sees the same progress", async ({ page, context, browser, baseURL }) => {
  const learner = await createLearner();
  await signIn(context, baseURL!, learner);
  const key = await answerKey("84");
  await page.goto("/lesson/84");
  await page.getByRole("button", { name: "Alıştırmalara başla" }).click();
  const answered: string[] = [];
  for (let i = 0; i < 2; i++) {
    const id = await currentQuestionId(page);
    const q = key.find((x) => x.id === id)!;
    await enterAnswer(page, q, q.answers[0]!);
    await page.getByRole("button", { name: "Kontrol et" }).click();
    await page.getByRole("button", { name: "Devam" }).click();
    answered.push(id);
  }
  const third = await currentQuestionId(page);

  await page.reload();
  await page.getByRole("button", { name: "Alıştırmalara devam et" }).click();
  expect(await currentQuestionId(page)).toBe(third);
  await expect(page.getByRole("progressbar")).toHaveAttribute("aria-valuenow", "2");

  // Second device: a separate browser context with its own backend session.
  const other = await browser.newContext();
  await signIn(other, baseURL!, learner);
  const phone = await other.newPage();
  await phone.goto("/home");
  await expect(phone.getByText(/2 \/ \d+ soru cevaplandı/)).toBeVisible();
  await phone.goto("/lesson/84");
  await phone.getByRole("button", { name: "Alıştırmalara devam et" }).click();
  expect(await currentQuestionId(phone)).toBe(third);
  await other.close();
});

test("a dropped request keeps the typed answer and retries with the same operation id", async ({ page, context, baseURL }) => {
  const learner = await createLearner();
  await signIn(context, baseURL!, learner);
  const key = await answerKey("83");
  await page.goto("/lesson/83");
  await page.getByRole("button", { name: "Alıştırmalara başla" }).click();
  // Move to the first text question.
  for (;;) {
    const id = await currentQuestionId(page);
    const q = key.find((x) => x.id === id)!;
    if (q.type === "fill") break;
    await enterAnswer(page, q, q.answers[0]!);
    await page.getByRole("button", { name: "Kontrol et" }).click();
    await page.getByRole("button", { name: "Devam" }).click();
  }
  const id = await currentQuestionId(page);
  const answer = key.find((x) => x.id === id)!.answers[0]!;
  const before = await answerCount(learner.id);

  const bodies: { operation_id: string }[] = [];
  let mode: "drop-request" | "drop-response" | "pass" = "drop-request";
  await page.route("**/api/v1/lesson-sessions/*/answers", async (route) => {
    bodies.push(route.request().postDataJSON());
    if (mode === "drop-request") return route.abort("internetdisconnected");
    if (mode === "drop-response") {
      // The backend records the answer but the browser never sees the response.
      await route.fetch();
      return route.abort("connectionreset");
    }
    return route.continue();
  });

  await page.getByLabel("Cevabın").fill(answer);
  await page.getByRole("button", { name: "Kontrol et" }).click();
  await expect(page.getByText("Cevabın gönderilemedi ama kaybolmadı.")).toBeVisible();
  await expect(page.getByLabel("Cevabın")).toHaveValue(answer);
  expect(await answerCount(learner.id)).toBe(before);

  mode = "drop-response";
  await page.getByRole("button", { name: "Tekrar dene" }).click();
  await expect(page.getByText("Cevabın gönderilemedi ama kaybolmadı.")).toBeVisible();
  expect(await answerCount(learner.id)).toBe(before + 1);

  mode = "pass";
  await page.getByRole("button", { name: "Tekrar dene" }).click();
  await expect(page.locator('section[aria-labelledby="feedback-title"]').getByRole("status")).toHaveText("Doğru!");
  expect(new Set(bodies.map((b) => b.operation_id)).size).toBe(1);
  expect(bodies).toHaveLength(3);
  // The idempotent replay did not record a second answer or award XP twice.
  expect(await answerCount(learner.id)).toBe(before + 1);
});

test("a completed lesson and its XP persist for a new session @mobile", async ({ page, context, browser, baseURL }) => {
  const learner = await createLearner();
  await signIn(context, baseURL!, learner);
  const key = await answerKey("83");
  await page.goto("/lesson/83");
  await page.getByRole("button", { name: "Alıştırmalara başla" }).click();
  await playToEnd(page, key);

  const other = await browser.newContext();
  await signIn(other, baseURL!, learner);
  const p2 = await other.newPage();
  const progress = await (await p2.request.get("/api/v1/progress")).json();
  expect(progress.completed_lesson_ids).toContain("83");
  expect(progress.xp).toBeGreaterThan(0);
  await p2.goto("/progress");
  await expect(p2.getByText(String(progress.xp)).first()).toBeVisible();
  await other.close();
});

test("Russian interface pins the session to Russian content", async ({ page, context, baseURL }) => {
  const learner = await createLearner("ru");
  await signIn(context, baseURL!, learner);
  await context.addCookies([{ name: "lingo_locale", value: "ru", url: baseURL! }]);
  const key = await answerKey("83", "ru");
  const starts: Request[] = [];
  page.on("request", (r) => r.method() === "POST" && r.url().endsWith("/sessions") && starts.push(r));
  await page.goto("/lesson/83");
  await expect(page.getByRole("heading", { level: 1, name: /Приветствие/ })).toBeVisible();
  await page.getByRole("button", { name: "Начать упражнения" }).click();
  await expect.poll(() => starts.length).toBe(1);
  expect(starts[0]!.postDataJSON()).toMatchObject({ locale: "ru" });
  const id = await currentQuestionId(page);
  const q = key.find((x) => x.id === id)!;
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(/[а-яё]/i);
  await page.getByRole("radio", { name: q.answers[0]!, exact: true }).click();
  await page.getByRole("button", { name: "Проверить" }).click();
  await expect(page.locator('section[aria-labelledby="feedback-title"]').getByRole("status")).toBeVisible();
});
