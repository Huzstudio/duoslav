import { expect, test } from "@playwright/test";
import { onboard, register } from "./support/auth";

test("synthetic listening skip survives a lost response without XP or curriculum progress @mobile", async ({ page }, testInfo) => {
  test.skip(process.env.DUOSLAV_E2E_OFFICIAL_TESTS !== "true", "requires isolated TEST_AUDIO_FIXTURE via scripts/docker-e2e.sh");
  await register(page);
  await onboard(page);
  const before = await (await page.request.get("/api/v1/progress")).json();
  const lesson = await (await page.request.get("/api/v1/lessons/__test_listening__")).json();
  expect(lesson.test_only).toBe(true);
  expect(lesson.questions[1].audio).toMatchObject({ test_only: true, provenance: "synthetic_test_fixture" });
  await page.goto("/lesson/__test_listening__");
  await expect(page.getByRole("heading", { level: 1 })).toContainText("TEST ONLY");
  await page.getByRole("button", { name: "Alıştırmalara başla", exact: true }).click();
  await page.getByLabel("Cevabın", { exact: true }).fill("test");
  await page.getByRole("button", { name: "Kontrol et", exact: true }).click();
  await page.getByRole("button", { name: "Devam", exact: true }).click();
  const bodies: { operation_id: string; reason: string }[] = [];
  const results: unknown[] = [];
  await page.route("**/api/v1/lesson-sessions/*/skip", async (route) => {
    bodies.push(route.request().postDataJSON());
    // Real backend commits both requests. Only the first response is lost in transit.
    const response = await route.fetch();
    expect(response.status()).toBe(200);
    results.push(await response.json());
    if (bodies.length === 1) return route.abort("connectionreset");
    return route.fulfill({ response });
  });
  await page.getByRole("button", { name: "Şu an dinleyemiyorum", exact: true }).click();
  await expect(page.getByText("Cevabın gönderilemedi ama kaybolmadı.")).toBeVisible();
  await page.getByRole("button", { name: "Tekrar dene", exact: true }).click();
  await expect(page.getByText("Atlandı", { exact: true })).toBeVisible();
  expect(bodies).toHaveLength(2);
  expect(bodies[0]).toEqual(bodies[1]);
  expect(bodies[0]!.reason).toBe("cannot_listen");
  expect(results[0]).toEqual(results[1]);
  expect(results[1]).toMatchObject({ result: "skipped", xp_awarded: 0, counts_toward_accuracy: false, listening_assessed: false });
  await page.locator('section[aria-labelledby="feedback-title"]').evaluate(async (el) => {
    await Promise.all(el.getAnimations({ subtree: true }).map((animation) => animation.finished));
  });
  await page.screenshot({ path: testInfo.outputPath("synthetic-skip.png"), fullPage: true });
  const completed = page.waitForResponse((r) => r.url().endsWith("/complete") && r.request().method() === "POST");
  await page.getByRole("button", { name: "Dersi bitir", exact: true }).click();
  const done = await completed;
  expect(done.status()).toBe(200);
  expect(await done.json()).toMatchObject({ skipped_count: 1, xp_awarded: 0, listening_assessed: false });
  await expect(page.getByRole("heading", { name: "Ders tamamlandı!" })).toBeVisible();
  const after = await (await page.request.get("/api/v1/progress")).json();
  expect(after.xp).toBe(before.xp);
  expect(after.completed_lesson_ids).toEqual(before.completed_lesson_ids);
  expect(after.streak_days).toBe(before.streak_days);
  const curriculum = await (await page.request.get("/api/v1/curriculum")).json();
  expect(curriculum.lessons.length).toBeGreaterThanOrEqual(329);
  expect(curriculum.lessons.some((l: { id: string }) => l.id === "__test_listening__")).toBe(false);
  const real = await (await page.request.get("/api/v1/lessons/83")).json();
  expect(real.questions.find((q: { type: string }) => q.type === "dict").audio).toMatchObject({ status: "unverified", url: null });
});
