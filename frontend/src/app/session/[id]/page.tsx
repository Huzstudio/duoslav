"use client";

import { useParams, useRouter } from "next/navigation";
import { useState } from "react";
import { LessonPlayer } from "@/components/lesson/lesson-player";
import { LessonResults } from "@/components/lesson/lesson-results";
import { RequireAuth } from "@/components/shell/require-auth";
import { ErrorState, PageLoading } from "@/components/ui";
import { useI18n } from "@/i18n/provider";
import type { LessonResult } from "@/lib/api";
import { useQuery } from "@/lib/hooks/use-query";
import { useApi } from "@/providers/api";

/** Review and placement sessions (no explanation step). */
function Session({ id }: { id: string }) {
  const api = useApi();
  const { locale } = useI18n();
  const router = useRouter();
  const q = useQuery(() => api.session(id), [api, id]);
  const [result, setResult] = useState<LessonResult | null>(null);
  if (q.error)
    return (
      <main className="mx-auto max-w-md p-6">
        <ErrorState error={q.error} onRetry={q.reload} />
      </main>
    );
  if (!q.data)
    return (
      <main className="mx-auto max-w-2xl p-6">
        <PageLoading />
      </main>
    );
  if (result) return <LessonResults result={result} />;
  return (
    <LessonPlayer
      session={q.data}
      contentLocale={locale}
      onFinished={setResult}
      onExit={() => router.push(q.data!.mode === "review" ? "/review" : q.data!.mode === "vocabulary" ? "/vocabulary" : "/home")}
    />
  );
}

export default function SessionPage() {
  const { id } = useParams<{ id: string }>();
  return (
    <RequireAuth onboarding="any">
      <Session id={id} />
    </RequireAuth>
  );
}
