"use client";
import { useMemo, useRef, useState } from "react";
import { useSearchParams } from "next/navigation";
import { Alert, Button, Card, ErrorState, Field, PageLoading, Textarea } from "@/components/ui";
import { useApi } from "@/providers/api";
import { useI18n } from "@/i18n/provider";
import { newOperationId, type WritingSubmission } from "@/lib/api";
import { useQuery } from "@/lib/hooks/use-query";

export function WritingCard({ item }: { item: WritingSubmission }) {
  const { m, locale } = useI18n();
  const t = m.writing;
  return (
    <Card className="flex flex-col gap-3">
      <p className="font-bold">
        {item.status === "automatically_checked"
          ? locale === "ru"
            ? "Автоматическая проверка завершена"
            : "Otomatik kontrol tamamlandı"
          : item.status === "reviewed"
            ? t.reviewed
            : t.pending}
      </p>
      <p className="text-sm text-ink-muted">{t.noAuto}</p>
      <p className="whitespace-pre-wrap break-words" lang="en">
        {item.text}
      </p>
      {item.feedback && (
        <div className="flex flex-col gap-3 border-t border-line pt-4">
          <h3 className="font-bold">{t.feedback}</h3>
          <p>
            <strong>{t.strengths}: </strong>
            {item.feedback.strengths}
          </p>
          <p>
            <strong>{t.improvements}: </strong>
            {item.feedback.improvements}
          </p>
          {item.feedback.issues?.map((issue, index) => (
            <div key={index} className="rounded-control bg-surface-muted p-3" lang="en">
              <p className="font-semibold">{issue.text}</p>
              <p>{issue.message}</p>
              {issue.suggestions.length > 0 && <p className="text-sm">{issue.suggestions.join(" · ")}</p>}
            </div>
          ))}
          {item.feedback.revised_example && (
            <p lang="en">
              <strong>{t.example}: </strong>
              {item.feedback.revised_example}
            </p>
          )}
        </div>
      )}
    </Card>
  );
}
export function WritingWorkspace() {
  const params = useSearchParams();
  return <WritingForm key={`${params.get("lesson")}:${params.get("question")}`} />;
}
function WritingForm() {
  const api = useApi();
  const { m } = useI18n();
  const t = m.writing;
  const params = useSearchParams();
  const lessonId = params.get("lesson");
  const questionId = params.get("question");
  const lesson = useQuery(() => (lessonId ? api.lesson(lessonId) : Promise.resolve(null)), [api, lessonId]);
  const history = useQuery(() => api.writingSubmissions(), [api]);
  const task = useMemo(() => lesson.data?.writingTasks?.find((x) => x.id === questionId), [lesson.data, questionId]);
  const [text, setText] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<unknown>(null);
  const [saved, setSaved] = useState<WritingSubmission | null>(null);
  const operation = useRef({ signature: "", id: "" });
  const submit = async () => {
    if (!lesson.data || !task) return;
    setBusy(true);
    setError(null);
    const body = { lesson_id: lesson.data.id, content_version: lesson.data.contentVersion, question_id: task.id, locale: lesson.data.contentLocale, text };
    const signature = JSON.stringify(body);
    if (operation.current.signature !== signature) operation.current = { signature, id: newOperationId() };
    try {
      setSaved(await api.submitWriting({ ...body, operation_id: operation.current.id }));
      history.reload();
    } catch (e) {
      setError(e);
    } finally {
      setBusy(false);
    }
  };
  return (
    <div className="flex flex-col gap-6">
      <h1 className="text-2xl font-extrabold">{t.title}</h1>
      <Alert tone="info">{t.intro}</Alert>
      {lesson.error ? (
        <ErrorState error={lesson.error} onRetry={lesson.reload} />
      ) : lesson.loading && lessonId ? (
        <PageLoading />
      ) : task ? (
        <Card className="flex flex-col gap-4">
          <h2 className="font-bold">{lesson.data?.title}</h2>
          <p className="whitespace-pre-wrap">{task.prompt}</p>
          <Field label={t.answer}>
            {(p) => (
              <Textarea
                id={p.id}
                value={text}
                onChange={(e) => {
                  setText(e.target.value);
                  setSaved(null);
                }}
                maxLength={6000}
                rows={10}
              />
            )}
          </Field>
          <p className="text-sm text-ink-muted">{text.length}/6000</p>
          {error != null && <ErrorState error={error} onRetry={submit} />}
          <Button loading={busy} disabled={text.trim().length < 20 || !!saved} onClick={submit}>
            {t.send}
          </Button>
          {saved && <Alert tone="success">{history.data?.some((item) => item.id === saved.id && item.status === "reviewed") ? t.reviewed : t.pending}</Alert>}
        </Card>
      ) : (
        <p>{t.choose}</p>
      )}
      <div className="flex items-center justify-between">
        <h2 className="text-xl font-bold">{t.history}</h2>
        <Button variant="secondary" onClick={history.reload}>
          {t.refresh}
        </Button>
      </div>
      {history.error ? (
        <ErrorState error={history.error} onRetry={history.reload} />
      ) : history.loading ? (
        <PageLoading />
      ) : history.data?.length ? (
        history.data.map((item) => <WritingCard key={item.id} item={item} />)
      ) : (
        <p>{t.noItems}</p>
      )}
    </div>
  );
}
