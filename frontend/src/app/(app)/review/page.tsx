"use client";

import { CheckCheck, RotateCcw } from "lucide-react";
import { useRouter } from "next/navigation";
import { useState } from "react";
import { Alert, Button, ButtonLink, Card, EmptyState, errorMessage, ErrorState, PageLoading, SectionHeading } from "@/components/ui";
import { useI18n } from "@/i18n/provider";
import { useQuery } from "@/lib/hooks/use-query";
import { useApi } from "@/providers/api";

export default function ReviewPage() {
  const { m, f, formatDate, locale } = useI18n();
  const api = useApi();
  const router = useRouter();
  const q = useQuery(() => api.reviewSummary(), [api]);
  const [starting, setStarting] = useState(false);
  const [error, setError] = useState<unknown>(null);
  if (q.error) return <ErrorState error={q.error} onRetry={q.reload} />;
  if (!q.data) return <PageLoading />;
  const r = q.data;

  const start = async () => {
    setStarting(true);
    setError(null);
    try {
      const s = await api.startReview();
      router.push(`/session/${s.id}`);
    } catch (e) {
      setError(e);
      setStarting(false);
    }
  };

  return (
    <div className="flex flex-col gap-6">
      <SectionHeading title={m.review.title} description={m.review.sub} />
      {r.dueCount === 0 ? (
        <EmptyState icon={<CheckCheck aria-hidden />} title={m.review.empty} description={m.review.emptySub} />
      ) : (
        <>
          <Card className="flex flex-col items-start gap-4 sm:flex-row sm:items-center">
            <span className="flex size-14 items-center justify-center rounded-full bg-accent-soft text-accent">
              <RotateCcw className="size-7" aria-hidden />
            </span>
            <p className="flex-1 text-lg font-extrabold">{f(m.review.due, { n: r.dueCount })}</p>
            {api.capabilities.reviewSessions && (
              <Button size="lg" onClick={start} loading={starting}>
                {m.review.start}
              </Button>
            )}
          </Card>
          {!api.capabilities.reviewSessions && <Alert tone="info">{m.review.sessionsUnavailable}</Alert>}
          {error != null && (
            <Alert tone="danger" live>
              {errorMessage(error, m)}
            </Alert>
          )}
          <ul className="flex flex-col gap-2">
            {r.items.map((it) => (
              <li key={it.questionId} className="rounded-control border border-line bg-surface px-4 py-3">
                <p className="font-semibold break-words">{it.prompt || "—"}</p>
                <p className="text-sm text-ink-muted">
                  {f(m.review.from, { lesson: it.lessonTitle })} · {formatDate(it.lastAnsweredAt, { day: "numeric", month: "short" })}
                </p>
              </li>
            ))}
          </ul>
        </>
      )}
      {/* Secondary study pages live here rather than in the main navigation, keeping its choices few. */}
      <div className="flex flex-wrap gap-2">
        <ButtonLink href="/dialogues" variant="secondary" size="sm">
          {locale === "ru" ? "Диалоги" : "Diyaloglar"}
        </ButtonLink>
        <ButtonLink href="/verbs" variant="secondary" size="sm">
          {locale === "ru" ? "Неправильные глаголы" : "Düzensiz fiiller"}
        </ButtonLink>
        <ButtonLink href="/offline" variant="secondary" size="sm">
          {locale === "ru" ? "Скачанные уроки" : "İndirilen dersler"}
        </ButtonLink>
        <ButtonLink href="/focus" variant="secondary" size="sm">
          {m.focus.title}
        </ButtonLink>
        <ButtonLink href="/writing" variant="secondary" size="sm">
          {m.writing.history}
        </ButtonLink>
      </div>
    </div>
  );
}
