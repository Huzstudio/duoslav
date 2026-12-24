"use client";
import { RequireAuth } from "@/components/shell/require-auth";
import { Alert, ButtonLink, Card, ErrorState, PageLoading } from "@/components/ui";
import { useApi } from "@/providers/api";
import { useI18n } from "@/i18n/provider";
import { useQuery } from "@/lib/hooks/use-query";
import type { QuestionType } from "@/lib/api";
function Focus() {
  const api = useApi();
  const { m } = useI18n();
  const q = useQuery(() => api.learningInsights(), [api]);
  return (
    <div className="flex flex-col gap-5">
      <h1 className="text-2xl font-extrabold">{m.focus.title}</h1>
      <Alert tone="info">{m.focus.basis}</Alert>
      {q.error ? (
        <ErrorState error={q.error} onRetry={q.reload} />
      ) : q.loading ? (
        <PageLoading />
      ) : q.data?.items.length ? (
        q.data.items.map((item) => (
          <Card key={item.lesson_id} className="flex flex-col gap-3">
            <h2 className="text-lg font-bold">{item.title}</h2>
            <p>
              {m.focus.remaining}: {item.latest_incorrect} / {item.attempted_questions}
            </p>
            <p>{item.question_types.map((type) => m.lesson.activityTypes[type as QuestionType] ?? type).join(" · ")}</p>
            <ButtonLink href={`/lesson/${encodeURIComponent(item.lesson_id)}`}>{m.focus.practice}</ButtonLink>
          </Card>
        ))
      ) : (
        <p>{m.focus.empty}</p>
      )}
      <ButtonLink href="/review" variant="secondary">
        {m.focus.toReview}
      </ButtonLink>
    </div>
  );
}
export default function FocusPage() {
  return (
    <RequireAuth>
      <Focus />
    </RequireAuth>
  );
}
