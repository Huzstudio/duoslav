"use client";
import { useCallback, useEffect, useState } from "react";
import { Alert, Button, ButtonLink, Card, SectionHeading } from "@/components/ui";
import { AudioControls } from "@/components/media/audio-controls";
import { useApi } from "@/providers/api";
import { useI18n } from "@/i18n/provider";
import { packs, savePack, deletePack, syncPack, type OfflinePack } from "@/lib/offline";
import { newOperationId } from "@/lib/api";
export default function OfflinePage() {
  const api = useApi(),
    { locale } = useI18n(),
    ru = locale === "ru";
  const [items, setItems] = useState<OfflinePack[]>([]),
    [selected, setSelected] = useState<string | null>(null),
    [value, setValue] = useState(""),
    [busy, setBusy] = useState(false),
    [error, setError] = useState(false);
  const reload = useCallback(async () => {
    const owner = localStorage.getItem("lingo.offline.owner");
    setItems(owner ? await packs(owner) : []);
  }, []);
  useEffect(() => {
    // Restore an explicitly downloaded local package after hydration.
    // eslint-disable-next-line react-hooks/set-state-in-effect
    void reload().catch(() => setError(true));
  }, [reload]);
  const pack = items.find((p) => p.id === selected);
  const question = pack?.session.questions.find((q) => !pack.session.answeredQuestionIds.includes(q.id) && !pack.answers.some((a) => a.questionId === q.id));
  async function sync() {
    if (!pack) return;
    setBusy(true);
    setError(false);
    try {
      await syncPack(api, pack);
      await reload();
    } catch {
      setError(true);
    } finally {
      setBusy(false);
    }
  }
  useEffect(() => {
    const handler = () => {
      if (pack) void sync();
    };
    window.addEventListener("online", handler);
    return () => window.removeEventListener("online", handler);
  });
  async function answer() {
    if (!pack || !question || !value.trim()) return;
    pack.answers.push({ questionId: question.id, answer: value, operationId: newOperationId() });
    await savePack(pack);
    setValue("");
    await reload();
  }
  return (
    <main className="mx-auto flex max-w-3xl flex-col gap-5 px-4 py-8">
      <SectionHeading
        title={ru ? "Скачанные уроки" : "İndirilen dersler"}
        description={
          ru
            ? "Ответы сохраняются на этом устройстве. Проверка и начисление XP выполняются сервером после подключения и входа в тот же аккаунт."
            : "Cevaplar bu cihazda saklanır. Bağlantı geldiğinde aynı hesapla sunucuda kontrol edilir ve XP o zaman hesaplanır."
        }
      />
      <ButtonLink href="/home" variant="secondary">
        {ru ? "На главную" : "Ana sayfa"}
      </ButtonLink>
      {error && (
        <Alert tone="warning">
          {ru
            ? "Не удалось синхронизировать. Проверьте подключение и войдите в аккаунт. Сохранённые ответы не удалены."
            : "Eşitleme tamamlanamadı. Bağlantını ve hesabına giriş yaptığını kontrol et. Kaydedilmiş cevaplar silinmedi."}
        </Alert>
      )}
      {!items.length && (
        <Card>
          {ru
            ? "Откройте урок онлайн и нажмите «Скачать». Выход из аккаунта удаляет скачанные уроки с этого устройства."
            : "Bir dersi çevrimiçiyken açıp İndir düğmesine bas. Hesaptan çıkış yaptığında bu cihazdaki indirilen dersler silinir."}
        </Card>
      )}
      {!pack ? (
        items.map((p) => (
          <Card key={p.id} className="flex flex-col gap-3">
            <p className="font-bold">{p.title}</p>
            <p>
              {p.answers.filter((a) => !a.feedback).length} {ru ? "ответов ожидают синхронизации" : "cevap eşitleme bekliyor"}
            </p>
            <div className="flex gap-2">
              <Button
                onClick={() => {
                  setSelected(p.id);
                  setError(false);
                }}
              >
                {ru ? "Открыть" : "Aç"}
              </Button>
              <Button
                variant="ghost"
                onClick={async () => {
                  if (p.answers.some((a) => !a.feedback)) return;
                  await deletePack(p.id);
                  await reload();
                }}
                disabled={p.answers.some((a) => !a.feedback)}
              >
                {ru ? "Удалить" : "Sil"}
              </Button>
            </div>
          </Card>
        ))
      ) : (
        <>
          <Button
            variant="ghost"
            onClick={() => {
              setSelected(null);
              setValue("");
            }}
          >
            {ru ? "Все уроки" : "Tüm dersler"}
          </Button>
          <Card className="flex flex-col gap-4">
            <h2 className="text-xl font-bold">{pack.title}</h2>
            {pack.lesson.contentVersion === pack.session.contentVersion && (
              <details>
                <summary className="cursor-pointer font-bold">{ru ? "Материалы урока" : "Ders içeriği"}</summary>
                <div className="flex flex-col gap-3 pt-3">
                  <p>{pack.lesson.explanation.body}</p>
                  {pack.lesson.explanation.text.map((t, i) => (
                    <p key={i} lang="en">
                      {t}
                    </p>
                  ))}
                  {pack.lesson.explanation.studyItems?.map((t) => (
                    <div key={t.id}>
                      <p lang="en">{t.en}</p>
                      <p>{t.translations[pack.locale as "tr" | "ru"]?.text}</p>
                    </div>
                  ))}
                </div>
              </details>
            )}
            {question ? (
              <>
                <p className="whitespace-pre-wrap">{question.prompt}</p>
                {question.tokens && <p lang="en">{question.tokens.join(" · ")}</p>}
                {question.audio && <AudioControls audio={question.audio} variant="us" />}
                {question.options?.length ? (
                  <div className="flex flex-col gap-2">
                    {question.options.map((o) => (
                      <Button key={o} variant={value === o ? "primary" : "secondary"} onClick={() => setValue(o)}>
                        {o}
                      </Button>
                    ))}
                  </div>
                ) : (
                  <label className="flex flex-col gap-2">
                    {ru ? "Ваш ответ" : "Cevabın"}
                    <textarea
                      value={value}
                      onChange={(e) => setValue(e.target.value)}
                      maxLength={4000}
                      rows={3}
                      className="rounded-control border border-line bg-surface p-3"
                    />
                  </label>
                )}
                <Button onClick={() => void answer()} disabled={!value.trim()}>
                  {ru ? "Сохранить и продолжить" : "Kaydet ve devam et"}
                </Button>
              </>
            ) : (
              <p>{ru ? "Ответы сохранены. Подключитесь для проверки." : "Cevaplar kaydedildi. Kontrol için bağlantı kur."}</p>
            )}
            <Button variant="secondary" onClick={() => void sync()} loading={busy}>
              {ru ? "Синхронизировать" : "Şimdi eşitle"}
            </Button>
            {pack.result && (
              <Alert tone="success">
                {pack.result.correct}/{pack.result.total} · {pack.result.xpEarned} XP
              </Alert>
            )}
          </Card>
          {pack.answers
            .filter((a) => a.feedback)
            .map((a) => (
              <Card key={a.questionId}>
                <p lang="en">{a.answer}</p>
                <p>{a.feedback?.verdict === "correct" ? (ru ? "Верно" : "Doğru") : ru ? "Проверьте ответ" : "Cevabını kontrol et"}</p>
                <p lang="en">{a.feedback?.canonical}</p>
                <p>{a.feedback?.explanation}</p>
              </Card>
            ))}
        </>
      )}
    </main>
  );
}
