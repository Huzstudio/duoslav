import { execFileSync } from "node:child_process";
import { expect, type Page } from "@playwright/test";

export const password = "actual-ui-test-password";
export const uniqueEmail = () => `ui-${crypto.randomUUID()}@example.test`;

export async function ready(page: Page) {
  await expect(page.getByText("Güvenlik kontrolü tamamlandı.").last()).toBeVisible({ timeout: 45_000 });
}
export async function credentials(page: Page, email: string, value = password) {
  await page.getByLabel("E-posta", { exact: true }).fill(email);
  await page.getByLabel("Şifre", { exact: true }).fill(value);
  await ready(page);
}
export async function submit(page: Page, action: "register" | "login") {
  await ready(page);
  const pending = page.waitForResponse((r) => r.url().endsWith(`/api/v1/auth/${action}`) && r.request().method() === "POST");
  await page.getByRole("button", { name: action === "register" ? "Hesap oluştur" : "Giriş yap", exact: true }).click();
  return pending;
}
export async function register(page: Page) {
  const email = uniqueEmail();
  await page.goto("/register");
  await credentials(page, email);
  const response = await submit(page, "register");
  expect(response.status()).toBe(200);
  const auth = await response.json();
  expect(auth.email_delivery).toBe("outbox_not_sent");
  expect(auth.user.email_verified).toBe(false);
  return { email, auth };
}
export async function onboard(page: Page) {
  // Registration redirects to verification first; onboarding is explicitly visited afterward.
  await page.goto("/onboarding");
  for (let i = 0; i < 3; i++) {
    await page.getByRole("radio").first().click();
    await page.getByRole("button", { name: "Devam et" }).click();
  }
  await page.getByRole("radio").first().click();
  await page.getByRole("button", { name: "Başlayalım" }).click();
  await expect(page).toHaveURL(/\/home/);
}
export async function logout(page: Page) {
  await page.goto("/profile");
  await page.getByRole("button", { name: "Çıkış yap", exact: true }).last().click();
  await expect(page).toHaveURL(/\/login/);
}

/** Restart only our isolated test stack with an official pass/fail secret; no app override. */
export function providerResult(result: "pass" | "fail") {
  const root = process.env.DUOSLAV_E2E_BACKEND_ROOT;
  const project = process.env.DUOSLAV_E2E_COMPOSE_PROJECT;
  if (process.env.DUOSLAV_E2E_OFFICIAL_TESTS !== "true" || !root || !project?.startsWith("duoslav-frontend-e2e-"))
    throw new Error("provider switching requires scripts/docker-e2e.sh's isolated test stack");
  execFileSync(
    "docker",
    [
      "compose",
      "-p",
      project,
      "--env-file",
      `${root}/deploy/turnstile-e2e.env.example`,
      "-f",
      `${root}/compose.yaml`,
      "-f",
      `${root}/deploy/compose.turnstile-e2e.yaml`,
      "-f",
      `${root}/database-port.yaml`,
      "up",
      "-d",
      "--no-deps",
      "--no-build",
      "--wait",
      "backend",
    ],
    {
      env: { ...process.env, TURNSTILE_SECRET_KEY: `${result === "pass" ? "1" : "2"}x0000000000000000000000000000000AA` },
      stdio: "pipe",
      timeout: 90_000,
    },
  );
}
