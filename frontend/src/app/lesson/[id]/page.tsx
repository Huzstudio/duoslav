"use client";

import { useParams, useRouter } from "next/navigation";
import { useCallback, useState } from "react";
import { LessonIntro } from "@/components/lesson/lesson-intro";
import { LessonPlayer } from "@/components/lesson/lesson-player";
import { LessonResults } from "@/components/lesson/lesson-results";
import { RequireAuth } from "@/components/shell/require-auth";
import { ButtonLink, ErrorState, PageLoading } from "@/components/ui";
import { useI18n } from "@/i18n/provider";
import type { LessonResult, LessonSession } from "@/lib/api";
import { useQuery } from "@/lib/hooks/use-query";
import { useApi } from "@/providers/api";

function Lesson({ id }: { id: string }) {
  const api = useApi();
  const { m } = useI18n();
  const router = useRouter();
  const q = useQuery(() => api.lesson(id), [api, id]);
  const [session, setSession] = useState<LessonSession | null>(null);
  const [starting, setStarting] = useState(false);
  const [startError, setStartError] = useState<unknown>(null);
  const [result, setResult] = useState<LessonResult | null>(null);
  const onExit = useCallback(() => router.push("/learn"), [router]);

  // A session is created (or the active one resumed) only when the learner starts practising,
  // so merely reading an explanation never leaves an unfinished session behind.
  const start = useCallback(async () => {
    setStarting(true);
    setStartError(null);
    try {
      setSession(await api.startLesson(id));
    } catch (e) {
      setStartError(e);
    } finally {
      setStarting(false);
    }
  }, [api, id]);

  const error = q.error ?? startError;
  if (error)
    return (
      <main className="mx-auto max-w-md p-6">
        <ErrorState error={error} onRetry={q.error ? q.reload : () => void start()}>
          <ButtonLink href="/learn">{m.home.openPath}</ButtonLink>
        </ErrorState>
      </main>
    );
  if (!q.data || q.loading)
    return (
      <main className="mx-auto max-w-2xl p-6">
        <PageLoading />
      </main>
    );
  if (result)
    return (
      <LessonResults
        result={result}
        onRetry={() => {
          setResult(null);
          setSession(null);
          void start();
        }}
      />
    );
  if (!session) return <LessonIntro lesson={q.data} answered={q.data.resumeAnswered ?? 0} starting={starting} onStart={() => void start()} />;
  return (
    <LessonPlayer key={session.id} session={session} contentLocale={q.data.contentLocale} rule={q.data.explanation} onFinished={setResult} onExit={onExit} />
  );
}

export default function LessonPage() {
  const { id } = useParams<{ id: string }>();
  return (
    <RequireAuth>
      <Lesson id={id} />
    </RequireAuth>
  );
}
