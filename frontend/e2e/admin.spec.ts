import AxeBuilder from "@axe-core/playwright";
import { expect, test } from "@playwright/test";
import { closeDb, createLearner, setRole, signIn } from "./support/backend";

test.afterAll(closeDb);

const LESSON = "85";

test("an editor drafts a correction and only a different administrator can publish it", async ({ browser, baseURL }) => {
  const editor = await createLearner();
  await setRole(editor.id, "admin");
  const reviewer = await createLearner();
  await setRole(reviewer.id, "admin");
  const learner = await createLearner();

  // Roles come from /auth/me: a learner is turned away in the UI and the backend refuses the record too.
  const lc = await browser.newContext();
  await signIn(lc, baseURL!, learner);
  const lp = await lc.newPage();
  await lp.goto("/admin");
  await expect(lp.getByText("Bu sayfaya erişim yetkin yok.")).toBeVisible();
  expect((await lp.request.get(`/api/v1/admin/lessons/${LESSON}`)).status()).toBe(403);
  const before = await (await lp.request.get(`/api/v1/lessons/${LESSON}`)).json();

  const ec = await browser.newContext();
  await signIn(ec, baseURL!, editor);
  const ep = await ec.newPage();
  await ep.goto("/admin");
  await ep.getByText("Düzeltmeler", { exact: true }).click();
  await ep.getByLabel("Ders kimliği").fill(LESSON);
  await ep.getByRole("button", { name: "Aç" }).first().click();
  const payloadBox = ep.getByLabel("Kaynak kaydı (JSON)");
  await expect(payloadBox).not.toHaveValue("");
  const record = JSON.parse(await payloadBox.inputValue());
  const marker = `E2E correction ${Date.now()}`;
  record.questions[0].explanation = `${record.questions[0].explanation} ${marker}`;
  await payloadBox.fill(JSON.stringify(record, null, 2));
  await ep.getByLabel("Düzeltme gerekçesi").fill("Clarify the explanation for the first activity (e2e).");
  await ep.getByRole("button", { name: "Taslak oluştur" }).click();
  const created = ep.getByText(/^Taslak oluşturuldu: /);
  await expect(created).toBeVisible();
  const draftId = (await created.textContent())!.match(/[0-9a-f-]{36}/)![0];

  // The author cannot publish their own draft.
  await ep.getByLabel("Taslak kimliği").fill(draftId);
  await ep.getByRole("button", { name: "Aç" }).nth(1).click();
  await ep.getByLabel("İnceleme notu").fill("Self review should be refused.");
  await ep.getByRole("button", { name: "Yayınla" }).click();
  await expect(ep.getByText("Kendi taslağını yayınlayamazsın; başka bir yönetici incelemeli.")).toBeVisible();

  const rc = await browser.newContext();
  await signIn(rc, baseURL!, reviewer);
  const rp = await rc.newPage();
  await rp.goto("/admin");
  await rp.getByText("Düzeltmeler", { exact: true }).click();
  await rp.getByLabel("Taslak kimliği").fill(draftId);
  await rp.getByRole("button", { name: "Aç" }).nth(1).click();
  await expect(rp.getByText("İnceleme bekliyor")).toBeVisible();
  await rp.getByLabel("İnceleme notu").fill("Checked against the source lesson; wording only.");
  await rp.getByRole("button", { name: "Yayınla" }).click();
  await expect(rp.getByText(/^Yayınlandı\. Yeni sürüm: /)).toBeVisible();
  const axe = await new AxeBuilder({ page: rp }).withTags(["wcag2a", "wcag2aa", "wcag21aa", "wcag22aa"]).analyze();
  expect(axe.violations.map((v) => v.id)).toEqual([]);

  const after = await (await lp.request.get(`/api/v1/lessons/${LESSON}`)).json();
  expect(after.content_version).not.toBe(before.content_version);
  // Learner payloads still carry no answer keys after publication.
  expect(JSON.stringify(after.questions)).not.toContain('"answers"');
  for (const c of [lc, ec, rc]) await c.close();
});
