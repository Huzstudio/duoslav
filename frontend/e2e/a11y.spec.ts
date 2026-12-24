import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";
import { answerKey, closeDb, createLearner, signIn } from "./support/backend";
import { currentQuestionId, enterAnswer } from "./support/lesson";

test.afterAll(closeDb);

async function audit(page: Page, name: string) {
  const r = await new AxeBuilder({ page }).withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"]).analyze();
  const summary = r.violations.map((v) => `${v.id} (${v.impact}): ${v.nodes.map((n) => n.target.join(" ")).join(", ")}`);
  expect(summary, `axe violations on ${name}`).toEqual([]);
}

for (const scheme of ["light", "dark"] as const) {
  test.describe(`${scheme} theme @mobile`, () => {
    // Entrance animations fade in from transparent; audit the settled UI, as reduced-motion users see it.
    test.use({ colorScheme: scheme, reducedMotion: "reduce" });

    test("public auth pages have no axe violations", async ({ page }) => {
      for (const path of ["/login", "/register", "/forgot-password"]) {
        await page.goto(path);
        await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
        await audit(page, path);
      }
    });

    test("signed-in pages and the lesson flow have no axe violations", async ({ page, context, baseURL }) => {
      const learner = await createLearner();
      await signIn(context, baseURL!, learner);
      for (const path of ["/home", "/learn", "/progress", "/review", "/settings", "/profile"]) {
        await page.goto(path);
        await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
        await audit(page, path);
      }
      const key = await answerKey("83");
      await page.goto("/lesson/83");
      await expect(page.getByRole("button", { name: "Alıştırmalara başla" })).toBeVisible();
      await audit(page, "lesson intro");
      await page.getByRole("button", { name: "Alıştırmalara başla" }).click();
      await audit(page, "question");
      const id = await currentQuestionId(page);
      const cur = key.find((x) => x.id === id)!;
      await enterAnswer(page, cur, cur.answers[0]!);
      await page.getByRole("button", { name: "Kontrol et" }).click();
      await expect(page.getByRole("button", { name: "Devam" })).toBeVisible();
      await audit(page, "feedback");
    });
  });
}

test("login form is fully keyboard operable in order", async ({ page }) => {
  await page.goto("/login");
  await page.getByLabel("E-posta").focus();
  await expect(page.getByLabel("E-posta")).toBeFocused();
  await page.keyboard.press("Tab");
  await expect(page.getByLabel("Şifre", { exact: true })).toBeFocused();
  await page.keyboard.press("Tab");
  // The show-password toggle is reachable and operable by keyboard.
  const toggle = page.getByRole("button", { name: /şifreyi göster/i });
  await expect(toggle).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(page.getByLabel("Şifre", { exact: true })).toHaveAttribute("type", "text");
  await page.keyboard.press("Tab");
  await expect(page.getByRole("link", { name: "Şifreni mi unuttun?" })).toBeFocused();
});

test("a question can be answered, checked and continued with the keyboard only", async ({ page, context, baseURL }) => {
  const learner = await createLearner();
  await signIn(context, baseURL!, learner);
  const key = await answerKey("83");
  await page.goto("/lesson/83");
  // The start button is focused on arrival so Enter starts practice.
  await expect(page.getByRole("button", { name: "Alıştırmalara başla" })).toBeFocused();
  await page.keyboard.press("Enter");
  const id = await currentQuestionId(page);
  const q = key.find((x) => x.id === id)!;
  expect(q.type).toBe("mc");
  // Number keys choose an option; Enter checks and then continues.
  await page.keyboard.press(String(q.options.indexOf(q.answers[0]!) + 1));
  await expect(page.getByRole("radio", { name: q.answers[0]!, exact: true })).toHaveAttribute("aria-checked", "true");
  await page.keyboard.press("Enter");
  const cont = page.getByRole("button", { name: "Devam" });
  await expect(cont).toBeVisible();
  await expect(cont).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(page.locator(`form[aria-labelledby="q-${id}"]`)).toHaveCount(0);

  // The exit dialog traps focus, closes with Escape and returns focus to its trigger.
  const exit = page.getByRole("button", { name: "Dersten çık" });
  await exit.focus();
  await page.keyboard.press("Enter");
  const dialog = page.getByRole("dialog");
  await expect(dialog).toBeVisible();
  await expect(dialog.locator(":focus")).toHaveCount(1);
  await page.keyboard.press("Escape");
  await expect(dialog).toBeHidden();
  await expect(exit).toBeFocused();
});
