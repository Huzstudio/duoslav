import { expect, test } from "@playwright/test";
import { credentials, logout, onboard, password, providerResult, ready, register, submit, uniqueEmail } from "./support/auth";

// All identities and sessions in this file are created by real UI forms, never database helpers.
test.beforeEach(() => {
  test.skip(process.env.DUOSLAV_E2E_OFFICIAL_TESTS !== "true", "run scripts/docker-e2e.sh for live official-key checks");
});

test("registration, invalid password and password-login retry use actual UI sessions @mobile", async ({ page }) => {
  const { email, auth } = await register(page);
  await onboard(page);
  await logout(page);
  await credentials(page, email, "incorrect-test-password");
  const denied = await submit(page, "login");
  expect(denied.status()).toBe(401);
  expect(denied.headers()["set-cookie"]).toBeUndefined();
  await expect(page.getByRole("alert").filter({ hasText: "E-posta ya da şifre hatalı" })).toBeVisible();
  await expect(page.getByLabel("E-posta", { exact: true })).toHaveValue(email);
  await expect(page.getByLabel("Şifre", { exact: true })).toHaveValue("incorrect-test-password");
  expect((await page.request.get("/api/v1/auth/me")).status()).toBe(401);
  await ready(page);
  await page.getByLabel("Şifre", { exact: true }).fill(password);
  const loggedIn = await submit(page, "login");
  expect(loggedIn.status()).toBe(200);
  expect((await loggedIn.json()).user.id).toBe(auth.user.id);
  await expect(page).toHaveURL(/\/profile(?:\?|$)/);
  expect((await (await page.request.get("/api/v1/auth/me")).json()).user.id).toBe(auth.user.id);
});

test("real Turnstile rejection preserves registration and login forms for retry @mobile", async ({ page }) => {
  test.setTimeout(240_000);
  const email = uniqueEmail();
  try {
    providerResult("fail");
    await page.goto("/register");
    await credentials(page, email);
    const denied = await submit(page, "register");
    expect(denied.status()).toBe(403);
    expect((await denied.json()).error.code).toBe("invalid_turnstile");
    await expect(page.getByText("Güvenlik kontrolü sunucuda reddedildi.", { exact: false })).toBeVisible();
    await expect(page.getByLabel("E-posta", { exact: true })).toHaveValue(email);
    await expect(page.getByLabel("Şifre", { exact: true })).toHaveValue(password);
    expect((await page.request.get("/api/v1/auth/me")).status()).toBe(401);
    providerResult("pass");
    expect((await submit(page, "register")).status()).toBe(200);
    await onboard(page);
    await logout(page);
    providerResult("fail");
    await credentials(page, email);
    const loginDenied = await submit(page, "login");
    expect(loginDenied.status()).toBe(403);
    expect((await loginDenied.json()).error.code).toBe("invalid_turnstile");
    await expect(page.getByText("Güvenlik kontrolü sunucuda reddedildi.", { exact: false })).toBeVisible();
    await expect(page.getByLabel("E-posta", { exact: true })).toHaveValue(email);
    await expect(page.getByLabel("Şifre", { exact: true })).toHaveValue(password);
    expect((await page.request.get("/api/v1/auth/me")).status()).toBe(401);
    providerResult("pass");
    expect((await submit(page, "login")).status()).toBe(200);
    await expect(page).toHaveURL(/\/profile(?:\?|$)/);
  } finally {
    providerResult("pass");
  }
});
