import { expect, test } from "@playwright/test";
import { answerKey, closeDb, createLearner, issueAccountToken, makeReviewsDue, reportsOf, sessionCount, setRole, signIn, userRow } from "./support/backend";
import { currentQuestionId, enterAnswer, playToEnd, practiseToEnd } from "./support/lesson";

// Contract 0.3.0 features against the real backend: practice modes, reports, profile,
// preferences, account deletion and the explicit handling of unverified listening media.
test.afterAll(closeDb);

test("placement chosen in onboarding runs a diagnostic session and saves a recommendation", async ({ page, context, baseURL }) => {
  const learner = await createLearner("tr", { onboarded: false });
  await signIn(context, baseURL!, learner);
  await page.goto("/onboarding");
  for (let i = 0; i < 3; i++) {
    await page.getByRole("radio").first().click();
    await page.getByRole("button", { name: "Devam et" }).click();
  }
  await page.getByRole("radio", { name: /Seviye testine gir/ }).click();
  const start = page.waitForRequest((r) => r.url().endsWith("/api/v1/placement/sessions"));
  await page.getByRole("button", { name: "Başlayalım" }).click();
  expect((await start).postDataJSON()).toMatchObject({ locale: "tr" });
  await expect(page).toHaveURL(/\/session\//);
  const answered = await practiseToEnd(page, 60);
  expect(answered).toBeGreaterThan(0);
  await expect(page.getByRole("heading", { name: "Seviyen belirlendi" })).toBeVisible();
  await expect(page.getByText("Başlangıç seviyen:")).toBeVisible();
  await expect(page.getByText(/resmî bir CEFR belgesi değildir/)).toBeVisible();
  await expect(page.getByText(/XP kazandırmaz/)).toBeVisible();
  const row = await userRow(learner.id);
  expect(row?.onboarded).toBe(true);
  expect(row?.placement_result).not.toBeNull();
});

test("mistakes become due reviews that run as a practice session without XP", async ({ page, context, baseURL }) => {
  const learner = await createLearner();
  await signIn(context, baseURL!, learner);
  const key = await answerKey("83");
  await page.goto("/lesson/83");
  await page.getByRole("button", { name: "Alıştırmalara başla" }).click();
  // Two wrong answers, the rest correct (still passes the 80% threshold).
  await playToEnd(page, key, { "83-2": "is", "83-4": "see" });
  expect(await makeReviewsDue(learner.id)).toBeGreaterThan(0);
  const xpBefore = (await (await page.request.get("/api/v1/progress")).json()).xp;

  await page.goto("/focus");
  await expect(page.getByRole("heading", { level: 1, name: "Odaklanılacak konular" })).toBeVisible();
  await expect(page.getByText(/Son yanıtı yanlış kalan soru: 2/)).toBeVisible();
  await expect(page.getByRole("link", { name: "Konuyu yeniden çalış" })).toHaveAttribute("href", "/lesson/83");
  await page.goto("/review");
  const start = page.waitForResponse((r) => r.url().endsWith("/api/v1/review/sessions"));
  await page.getByRole("button", { name: "Tekrara başla" }).click();
  expect((await start).status()).toBe(200);
  await practiseToEnd(page);
  await expect(page.getByRole("heading", { name: "Tekrar tamamlandı" })).toBeVisible();
  await expect(page.getByText(/XP kazandırmaz/)).toBeVisible();
  expect((await (await page.request.get("/api/v1/progress")).json()).xp).toBe(xpBefore);
});

test("an empty review queue is explained, not shown as an error", async ({ page, context, baseURL }) => {
  const learner = await createLearner();
  await signIn(context, baseURL!, learner);
  await page.goto("/review");
  await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
  await expect(page.getByText("Bir şeyler ters gitti")).toHaveCount(0);
});

test("vocabulary lists source words, searches on the server and runs a practice session", async ({ page, context, baseURL }) => {
  const learner = await createLearner();
  await signIn(context, baseURL!, learner);
  await page.goto("/vocabulary");
  await expect(page.getByText(/\d+ kelime/).first()).toBeVisible();
  const search = page.waitForRequest((r) => r.url().includes("/api/v1/vocabulary?search=hello"));
  await page.getByPlaceholder("Kelime ya da anlam ara").fill("hello");
  await search;
  await expect(page.getByText("hello", { exact: true }).first()).toBeVisible();

  await page.getByRole("button", { name: "Kelime alıştırması" }).click();
  await expect(page).toHaveURL(/\/session\//);
  await practiseToEnd(page);
  await expect(page.getByRole("heading", { name: "Kelime alıştırması tamamlandı" })).toBeVisible();
});

test("a learner reports an answer and staff resolve it with a note", async ({ page, context, browser, baseURL }) => {
  const learner = await createLearner();
  await signIn(context, baseURL!, learner);
  await page.goto("/lesson/83");
  await page.getByRole("button", { name: "Alıştırmalara başla" }).click();
  const key = await answerKey("83");
  const id = await currentQuestionId(page);
  const q = key.find((x) => x.id === id)!;
  await enterAnswer(
    page,
    q,
    q.options.find((o) => !q.answers.includes(o))!,
  );
  await page.getByRole("button", { name: "Kontrol et" }).click();
  const note = `Both greetings seem fine here (${Date.now()}).`;
  await page.getByRole("button", { name: "Sorun bildir" }).click();
  const dialog = page.getByRole("dialog");
  await dialog.getByText("Cevabım da doğru olmalıydı").click();
  await dialog.getByRole("textbox", { name: "Açıklama" }).fill(note);
  const post = page.waitForRequest((r) => r.url().endsWith("/api/v1/reports") && r.method() === "POST");
  await dialog.getByRole("button", { name: "Gönder" }).click();
  expect((await post).postDataJSON()).toMatchObject({ lesson_id: "83", question_id: id, kind: "answer_rejected" });
  await expect(dialog.getByText("Teşekkürler! Bildirimini inceleyeceğiz.")).toBeVisible();
  const [mine] = await reportsOf(learner.id);
  expect(mine).toMatchObject({ status: "open", question_id: id });
  expect(mine!.content_version).toMatch(/^sha256:/);

  const editor = await createLearner();
  await setRole(editor.id, "editor");
  const ec = await browser.newContext();
  await signIn(ec, baseURL!, editor);
  const ep = await ec.newPage();
  await ep.goto("/admin");
  // Roles now come from /auth/me, so staff see the admin entry in navigation.
  await expect(ep.locator('a[href="/admin"]').first()).toBeVisible();
  await ep.getByText("Bildirimler", { exact: true }).click();
  const card = ep.locator("li").filter({ hasText: note });
  await card.getByLabel("Çözüm notu").fill("Only the morning greeting fits 9 a.m.; key unchanged.");
  await card.getByRole("button", { name: "Reddet" }).click();
  await expect(card.getByText("Reddedildi")).toBeVisible();
  expect((await reportsOf(learner.id))[0]).toMatchObject({ status: "dismissed", resolution: "Only the morning greeting fits 9 a.m.; key unchanged." });
  await ec.close();
});

test("dictations without verified audio are listed, never played, and excluded from results", async ({ page, context, baseURL }) => {
  const learner = await createLearner();
  await signIn(context, baseURL!, learner);
  const key = await answerKey("83");
  const lesson = await (await page.request.get("/api/v1/lessons/83?locale=tr")).json();
  const dict = lesson.questions.find((q: { type: string }) => q.type === "dict");
  expect(dict.audio).toEqual({ status: "unverified", url: null, slow_url: null });
  await page.goto("/lesson/83");
  await expect(page.getByText("Doğrulanmış ses kaydı bekliyor")).toBeVisible();
  await page.getByRole("button", { name: "Alıştırmalara başla" }).click();
  const seen = await playToEnd(page, key);
  expect(seen).not.toContain(dict.id);
  await expect(page.getByRole("button", { name: "Şu an dinleyemiyorum" })).toHaveCount(0);
  await expect(page.getByText(/2 etkinlik henüz kullanılamadığı için/)).toBeVisible();
});

test("display name and presentation preferences persist on the backend", async ({ page, context, baseURL }) => {
  const learner = await createLearner();
  await signIn(context, baseURL!, learner);
  await page.goto("/profile");
  await page.getByLabel("Görünen ad").fill("Deniz");
  await page.getByRole("button", { name: "Kaydet" }).click();
  await expect(page.getByText("Görünen adın kaydedildi.")).toBeVisible();
  expect((await userRow(learner.id))?.display_name).toBe("Deniz");

  await page.goto("/settings");
  const put = page.waitForResponse((r) => r.url().endsWith("/api/v1/preferences") && r.request().method() === "PUT");
  await page.getByText("Koyu", { exact: true }).click();
  expect((await put).status()).toBe(200);
  const prefs = await (await page.request.get("/api/v1/preferences")).json();
  expect(prefs.theme).toBe("dark");
});

test("account deletion requires the password and reports the outcome honestly", async ({ page, context, baseURL }) => {
  const learner = await createLearner();
  // Give the account a real password through the reset flow (the only local way without Turnstile).
  const tok = await issueAccountToken(learner.id, "reset");
  await page.goto(`/auth/reset-password#token=${tok}`);
  await page.getByLabel(/Yeni şifre/).fill("delete-me-passphrase");
  await page.getByRole("button", { name: "Şifreyi güncelle" }).click();
  await expect(page.getByRole("link", { name: "Giriş yap" })).toBeVisible();

  await signIn(context, baseURL!, learner);
  await page.goto("/profile");
  await page.getByRole("button", { name: "Hesabımı kalıcı olarak sil" }).click();
  const dialog = page.getByRole("dialog");
  await dialog.getByLabel("Onaylamak için şifreni gir").fill("wrong-password-here");
  await dialog.getByRole("button", { name: "Hesabımı kalıcı olarak sil" }).click();
  await expect(dialog.getByRole("alert")).toBeVisible();
  expect(await sessionCount(learner.id)).toBe(1);

  await dialog.getByLabel("Onaylamak için şifreni gir").fill("delete-me-passphrase");
  const del = page.waitForResponse((r) => r.url().endsWith("/api/v1/account") && r.request().method() === "DELETE");
  await dialog.getByRole("button", { name: "Hesabımı kalıcı olarak sil" }).click();
  expect((await del).status()).toBe(200);
  await expect(page).toHaveURL(/\/account-deleted/);
  await expect(page.getByRole("heading", { name: "Hesabın silindi" })).toBeVisible();
  // No uploads were made, so no provider cleanup is outstanding and none is claimed.
  await expect(page.getByText(/henüz tamamlanmadı/)).toHaveCount(0);
  expect(await sessionCount(learner.id)).toBe(0);
  const after = await userRow(learner.id);
  expect(after === undefined || after.deleting_at !== null).toBe(true);
});
