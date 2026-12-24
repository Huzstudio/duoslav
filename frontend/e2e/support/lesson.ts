import { expect, type Page } from "@playwright/test";
import type { KeyedQuestion } from "./backend";

const words = (s: string) =>
  s
    .toLowerCase()
    .replace(/[.,!?;:]/g, "")
    .split(/\s+/)
    .filter(Boolean);

/** Id of the question currently on screen (the form is labelled by `q-<id>`). */
export async function currentQuestionId(page: Page) {
  const label = await page.locator("main form").getAttribute("aria-labelledby");
  return label!.replace(/^q-/, "");
}

/** Fills in an answer through the real UI controls for the question type. */
export async function enterAnswer(page: Page, q: KeyedQuestion, answer: string) {
  if (q.type === "mc" || q.type === "meaning") {
    await page.getByRole("radio", { name: answer, exact: true }).click();
  } else if (q.type === "order") {
    for (const w of words(answer))
      await page
        .getByRole("button", { name: `${w} kelimesini ekle`, exact: true })
        .first()
        .click();
  } else {
    await page.getByLabel("Cevabın").fill(answer);
  }
}

/**
 * Answers every remaining question with the key's first answer unless overridden, and returns
 * the ids answered. Stops at the results screen.
 */
export async function playToEnd(page: Page, key: KeyedQuestion[], overrides: Record<string, string> = {}) {
  const byId = new Map(key.map((q) => [q.id, q]));
  const seen: string[] = [];
  for (let i = 0; i < key.length + 1; i++) {
    const done = page.getByRole("link", { name: "Ana sayfaya dön" });
    if (await done.isVisible().catch(() => false)) break;
    const id = await currentQuestionId(page);
    const q = byId.get(id)!;
    expect(q.availability, `question ${id} shown to the learner`).toBe("ready");
    await enterAnswer(page, q, overrides[id] ?? q.answers[0]!);
    await page.getByRole("button", { name: "Kontrol et" }).click();
    const cont = page.getByRole("button", { name: /^(Devam|Dersi bitir)$/ });
    await expect(cont).toBeVisible();
    seen.push(id);
    await cont.click();
    await expect(page.locator(`form[aria-labelledby="q-${id}"]`)).toHaveCount(0);
  }
  await expect(page.getByRole("link", { name: "Ana sayfaya dön" })).toBeVisible();
  return seen;
}

/**
 * Answers whatever practice question is on screen without an answer key (practice snapshots
 * come from many lessons). Correctness is still decided by the backend.
 */
export async function answerAnything(page: Page) {
  const radio = page.getByRole("radio");
  const add = page.getByRole("button", { name: /kelimesini ekle$/ });
  const text = page.getByLabel("Cevabın");
  await expect(radio.or(add).or(text).first()).toBeVisible();
  if ((await radio.count()) > 0) await radio.first().click();
  else if ((await add.count()) > 0) {
    while ((await add.count()) > 0 && (await add.first().isEnabled())) await add.first().click();
  } else await text.fill("test");
  await page.getByRole("button", { name: "Kontrol et" }).click();
}

/** Plays a practice session to its results screen; returns how many questions were answered. */
export async function practiseToEnd(page: Page, max = 60) {
  const results = page.getByRole("link", { name: "Ana sayfaya dön" });
  for (let i = 0; i < max; i++) {
    await expect(results.or(page.locator("main form")).first()).toBeVisible();
    if (await results.isVisible()) return i;
    const id = await currentQuestionId(page);
    await answerAnything(page);
    await page.getByRole("button", { name: /^(Devam|Dersi bitir)$/ }).click();
    await expect(page.locator(`form[aria-labelledby="q-${id}"]`)).toHaveCount(0);
  }
  await expect(results).toBeVisible();
  return max;
}
