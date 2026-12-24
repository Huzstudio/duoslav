"use client";
import { useState } from "react";
import { Alert, Button, Card, ErrorState, Field, PageLoading, Textarea } from "@/components/ui";
import { useI18n } from "@/i18n/provider";
import { useApi } from "@/providers/api";
import { useQuery } from "@/lib/hooks/use-query";
import type { WritingSubmission } from "@/lib/api";
function ReviewCard({ item, onDone }: { item: WritingSubmission; onDone: () => void }) {
  const api = useApi();
  const { m } = useI18n();
  const t = m.writing;
  const [strengths, setStrengths] = useState("");
  const [improvements, setImprovements] = useState("");
  const [example, setExample] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<unknown>(null);
  const submit = async () => {
    setBusy(true);
    setError(null);
    try {
      await api.reviewWriting(item.id, { strengths, improvements, revised_example: example });
      onDone();
    } catch (e) {
      setError(e);
    } finally {
      setBusy(false);
    }
  };
  return (
    <Card data-testid={`writing-review-${item.id}`} className="flex flex-col gap-4">
      <p className="font-bold">{item.lesson_id}</p>
      <p className="whitespace-pre-wrap">{item.prompt}</p>
      <blockquote className="whitespace-pre-wrap rounded-control bg-surface-sunken p-4" lang="en">
        {item.text}
      </blockquote>
      <p className="text-sm text-ink-muted">{t.noAuto}</p>
      {item.own_submission ? (
        <Alert tone="warning">{t.own}</Alert>
      ) : item.status === "reviewed" ? (
        <Alert tone="info">{t.reviewed}</Alert>
      ) : (
        <>
          <Field label={t.strengths}>{(p) => <Textarea id={p.id} value={strengths} onChange={(e) => setStrengths(e.target.value)} maxLength={2000} />}</Field>
          <Field label={t.improvements}>
            {(p) => <Textarea id={p.id} value={improvements} onChange={(e) => setImprovements(e.target.value)} maxLength={2000} />}
          </Field>
          <Field label={t.example}>{(p) => <Textarea id={p.id} value={example} onChange={(e) => setExample(e.target.value)} maxLength={2000} />}</Field>
          {error != null && <ErrorState error={error} onRetry={submit} />}
          <Button onClick={submit} loading={busy} disabled={[strengths, improvements, example].some((x) => x.trim().length < 10)}>
            {t.submitReview}
          </Button>
        </>
      )}
    </Card>
  );
}
export function WritingReviewPanel() {
  const api = useApi();
  const { m } = useI18n();
  const t = m.writing;
  const q = useQuery(() => api.writingQueue(), [api]);
  return (
    <div className="flex flex-col gap-4">
      <h2 className="text-xl font-bold">{t.writingTab}</h2>
      <Alert tone="info">{t.intro}</Alert>
      {q.error ? (
        <ErrorState error={q.error} onRetry={q.reload} />
      ) : q.loading ? (
        <PageLoading />
      ) : q.data?.length ? (
        q.data.map((item) => <ReviewCard key={item.id} item={item} onDone={q.reload} />)
      ) : (
        <p>{t.noItems}</p>
      )}
    </div>
  );
}
