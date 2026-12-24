"use client";
import { useState } from "react";
import { useRouter } from "next/navigation";
import { Alert, Button, Card, ErrorState, PageLoading, SectionHeading, errorMessage } from "@/components/ui";
import { useI18n } from "@/i18n/provider";
import { useApi } from "@/providers/api";
import { useQuery } from "@/lib/hooks/use-query";
export default function DialoguesPage() {
  const api = useApi(),
    router = useRouter(),
    { locale, m } = useI18n(),
    ru = locale === "ru";
  const q = useQuery(() => api.dialogues(), [api, locale]);
  const [busy, setBusy] = useState<string | null>(null),
    [error, setError] = useState<unknown>(null);
  async function start(id: string) {
    setBusy(id);
    setError(null);
    try {
      const s = await api.startDialogue(id);
      router.push(`/session/${s.id}`);
    } catch (e) {
      setError(e);
      setBusy(null);
    }
  }
  return (
    <div className="flex flex-col gap-5">
      <SectionHeading
        title={ru ? "Диалоги" : "Diyaloglar"}
        description={
          ru
            ? "Слушайте собеседника и выбирайте подходящую реплику. После ответа можно прослушать перевод."
            : "Karşındakini dinle ve uygun cevabı seç. Cevabını kontrol ettikten sonra karşılığını Türkçe ve Rusça dinleyebilirsin."
        }
      />
      {error != null && (
        <Alert tone="danger" live>
          {errorMessage(error, m)}
        </Alert>
      )}
      {q.error ? (
        <ErrorState error={q.error} onRetry={q.reload} />
      ) : !q.data ? (
        <PageLoading />
      ) : (
        q.data.items.map((d) => (
          <Card key={d.id} className="flex flex-col gap-3 sm:flex-row sm:items-center">
            <div className="flex-1">
              <h2 className="font-bold">{d.title}</h2>
              <p className="text-sm text-ink-muted">
                {d.focus} · {d.steps} {ru ? "реплики" : "adım"}
              </p>
            </div>
            <Button loading={busy === d.id} disabled={busy !== null} onClick={() => void start(d.id)}>
              {ru ? "Начать" : "Başla"}
            </Button>
          </Card>
        ))
      )}
    </div>
  );
}
