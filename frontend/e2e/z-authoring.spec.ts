import { expect, test } from "@playwright/test";
import { closeDb, createLearner, setRole, signIn } from "./support/backend";

test.afterAll(closeDb);
test("guided authoring saves a private bilingual lesson and another admin publishes it", async ({ page, context, browser, baseURL }, testInfo) => {
  test.skip(process.env.DUOSLAV_E2E_OFFICIAL_TESTS !== "true", "requires expanded real backend");
  test.setTimeout(120_000);
  const author = await createLearner();
  const reviewer = await createLearner();
  await setRole(author.id, "admin");
  await setRole(reviewer.id, "admin");
  await signIn(context, baseURL!, author);
  await page.goto("/admin");
  await page.getByText("Yeni dersler", { exact: true }).click();
  await page.getByText("Yeni ders oluştur", { exact: true }).click();
  const marker = `Synthetic authoring ${Date.now()}`;
  await page.getByLabel("Türkçe başlık", { exact: true }).fill(marker);
  await page.getByLabel("Rusça başlık", { exact: true }).fill("Тестовый урок для изолированной проверки");
  await page.getByLabel("Türkçe öğrenme hedefi", { exact: true }).fill("Basit bir çalışma odasını tarif edebilirim.");
  await page.getByLabel("Rusça öğrenme hedefi", { exact: true }).fill("Могу описать простую учебную комнату.");
  await page
    .getByLabel("Türkçe konu açıklaması", { exact: true })
    .fill("Bir yerde bulunan nesneleri anlatırken tekilde there is, çoğulda there are kullan. Bu yalnızca izole test ortamındaki örnektir.");
  await page
    .getByLabel("Rusça konu açıklaması", { exact: true })
    .fill("Для описания предметов используйте there is в единственном и there are во множественном числе. Это синтетический тестовый урок.");
  await page
    .getByLabel(/Özgün İngilizce okuma metni/)
    .fill(
      "This fictional room is used only for an isolated software test. There is a desk by the window. There are four chairs near the door. A blue notebook is on the desk. The room is quiet, and the students can read there after lunch.",
    );
  await page.getByLabel(/Diyalog: en az/).fill("A: Is there a desk?\nB: Yes, there is.\nA: Are there chairs?\nB: Yes, there are four chairs.");
  for (let i = 0; i < 3; i++) {
    await page.getByLabel(`${i + 1} · EN`, { exact: true }).fill(["There is a desk.", "There are four chairs.", "The room is quiet."][i]!);
    await page
      .getByLabel(`${i + 1} · TR`, { exact: true })
      .first()
      .fill(["Bir masa var.", "Dört sandalye var.", "Oda sessiz."][i]!);
    await page
      .getByLabel(`${i + 1} · RU`, { exact: true })
      .first()
      .fill(["Есть стол.", "Есть четыре стула.", "Комната тихая."][i]!);
  }
  for (let i = 0; i < 4; i++) {
    await page.getByLabel(`${i + 1} · English`, { exact: true }).fill(["desk", "chair", "window", "quiet"][i]!);
    await page
      .getByLabel(`${i + 1} · TR`, { exact: true })
      .last()
      .fill(["masa", "sandalye", "pencere", "sessiz"][i]!);
    await page
      .getByLabel(`${i + 1} · RU`, { exact: true })
      .last()
      .fill(["стол", "стул", "окно", "тихий"][i]!);
    await page.getByLabel(`${i + 1} · Örnek`, { exact: true }).fill(["There is a desk.", "There is a chair.", "The window is open.", "The room is quiet."][i]!);
  }
  for (let i = 0; i < 5; i++) {
    await page
      .getByLabel("Türkçe soru yönergesi", { exact: true })
      .nth(i)
      .fill(`Test ${i + 1}: İngilizce evet yaz.`);
    await page
      .getByLabel("Rusça soru yönergesi", { exact: true })
      .nth(i)
      .fill(`Тест ${i + 1}: напишите английское yes.`);
    await page.getByLabel("Geçerli cevaplar (her biri ayrı satırda)", { exact: true }).nth(i).fill("yes");
    await page.getByLabel("Türkçe cevap gerekçesi", { exact: true }).nth(i).fill("Bu sentetik testte istenen sözcük yes; gerçek müfredat sorusu değildir.");
    await page.getByLabel("Rusça cevap gerekçesi", { exact: true }).nth(i).fill("В синтетическом тесте требуется yes; это не материал реального курса.");
  }
  await page.getByLabel("Yayıncı", { exact: true }).fill("British Council");
  await page.getByLabel("Kaynak başlığı", { exact: true }).fill("A1–A2 grammar reference; no copied exercise");
  await page.getByLabel("HTTPS kaynak bağlantısı", { exact: true }).fill("https://learnenglish.britishcouncil.org/free-resources/grammar/a1-a2");
  await page
    .getByLabel("İçerik ve kaynak gerekçesi", { exact: true })
    .fill("Synthetic content for isolated form/publication checks; never production teaching material.");
  const creation = page.waitForResponse((r) => r.url().endsWith("/api/v1/admin/new-lessons") && r.request().method() === "POST");
  await page.getByRole("button", { name: "Özel taslağı kaydet" }).click();
  const response = await creation;
  expect(response.status()).toBe(200);
  const draft = await response.json();
  expect((await page.request.get(`/api/v1/lessons/${draft.lesson_id}`)).status()).toBe(404);
  const own = page.getByTestId(`new-draft-${draft.draft_id}`);
  await expect(own.getByText("Yayımlama için farklı bir admin gerekli")).toBeVisible();
  const other = await browser.newContext();
  await signIn(other, baseURL!, reviewer);
  const staff = await other.newPage();
  await staff.goto("/admin");
  await staff.getByText("Yeni dersler", { exact: true }).click();
  const card = staff.getByTestId(`new-draft-${draft.draft_id}`);
  await card.getByText("İki dilde içerik ve kaynaklar", { exact: true }).click();
  await expect(card.getByText("There is a desk.", { exact: false }).first()).toBeVisible();
  await card.getByLabel("İnceleme notu", { exact: true }).fill("Reviewed both language versions, examples and keys for the isolated test only.");
  await card.getByRole("button", { name: "İnceleyip yayımla" }).click();
  await expect(card.getByText("Yayımlandı", { exact: true })).toBeVisible();
  expect((await staff.request.get(`/api/v1/lessons/${draft.lesson_id}`)).status()).toBe(200);
  await staff.screenshot({ path: testInfo.outputPath("new-lesson-publication.png"), fullPage: true, animations: "disabled" });
  await page.getByRole("button", { name: "Başka ders oluştur" }).click();
  await expect(page.getByLabel("Türkçe başlık", { exact: true })).toHaveValue("");
  await other.close();
});
