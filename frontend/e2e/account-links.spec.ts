import { expect, test } from "@playwright/test";
import { accountState, closeDb, createLearner, createSession, issueAccountToken, setEmailVerified } from "./support/backend";

// The backend emails `/auth/<page>#token=…`; these tests open exactly that link shape.
test.afterAll(closeDb);

test("email verification link consumes the fragment token once and strips it from the URL", async ({ page }) => {
  const learner = await createLearner();
  await setEmailVerified(learner.id, false);
  const tok = await issueAccountToken(learner.id, "verify");
  const verify = page.waitForRequest((r) => r.url().endsWith("/api/v1/auth/verify"));
  await page.goto(`/auth/verify-email#token=${tok}`);
  expect((await verify).postDataJSON()).toEqual({ token: tok });
  await expect(page.getByRole("heading", { name: "E-posta adresin doğrulandı" })).toBeVisible();
  expect(page.url()).not.toContain(tok);
  expect((await accountState(learner.id)).email_verified).toBe(true);

  // Reusing the link is rejected by the backend and shown as expired.
  await page.goto(`/auth/verify-email#token=${tok}`);
  await expect(page.getByRole("heading", { name: "Bağlantının süresi doldu" })).toBeVisible();
});

test("password reset link sets a new password and the backend revokes sessions", async ({ page }) => {
  const learner = await createLearner();
  await createSession(learner.id);
  const before = await accountState(learner.id);
  const tok = await issueAccountToken(learner.id, "reset");
  await page.goto(`/auth/reset-password#token=${tok}`);
  await expect(page.getByLabel(/Yeni şifre/)).toBeVisible();
  expect(page.url()).not.toContain(tok);
  await page.getByLabel(/Yeni şifre/).fill("a-brand-new-passphrase");
  const consume = page.waitForResponse((r) => r.url().endsWith("/api/v1/auth/password-reset/consume"));
  await page.getByRole("button", { name: /Şifreyi (güncelle|kaydet|değiştir)/ }).click();
  expect((await consume).status()).toBe(200);
  await expect(page.getByRole("link", { name: "Giriş yap" })).toBeVisible();
  const after = await accountState(learner.id);
  expect(after.password_hash).not.toBe(before.password_hash);
  expect(after.sessions).toBe(0);
});

test("an expired reset link is rejected by the backend and offers a new one", async ({ page }) => {
  const learner = await createLearner();
  const tok = await issueAccountToken(learner.id, "reset", { expired: true });
  await page.goto(`/auth/reset-password#token=${tok}`);
  await page.getByLabel(/Yeni şifre/).fill("a-brand-new-passphrase");
  await page.getByRole("button", { name: /Şifreyi (güncelle|kaydet|değiştir)/ }).click();
  await expect(page.getByRole("link", { name: "Sıfırlama bağlantısı gönder" })).toBeVisible();
});
