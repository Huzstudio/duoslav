"use client";

import { ClipboardCheck, Target } from "lucide-react";
import { useRouter } from "next/navigation";
import { useState } from "react";
import { LessonNode } from "@/components/learn/lesson-node";
import { isAssessmentKind } from "@/components/learn/kind";
import { NotAvailable } from "@/components/shell/not-available";
import { Alert, Button, Card, EmptyState, errorMessage, ErrorState, PageLoading, SectionHeading } from "@/components/ui";
import { useI18n } from "@/i18n/provider";
import { useQuery } from "@/lib/hooks/use-query";
import { useApi } from "@/providers/api";

export default function TestsPage() {
  const { m } = useI18n();
  const api = useApi();
  const router = useRouter();
  const q = useQuery(() => api.learningPath(), [api]);
  const [starting, setStarting] = useState(false);
  const [error, setError] = useState<unknown>(null);
  if (q.error) return <ErrorState error={q.error} onRetry={q.reload} />;
  if (!q.data) return <PageLoading />;
  const tests = q.data.levels.flatMap((l) =>
    l.modules.flatMap((mod) => mod.lessons.filter((x) => isAssessmentKind(x.kind)).map((x) => ({ ...x, cefr: l.cefr }))),
  );

  return (
    <div className="flex flex-col gap-6">
      <SectionHeading title={m.tests.title} description={m.tests.sub} />
      <Card className="flex flex-col items-start gap-4 sm:flex-row sm:items-center">
        <span className="flex size-14 items-center justify-center rounded-full bg-accent-soft text-accent">
          <Target className="size-7" aria-hidden />
        </span>
        <div className="flex-1">
          <h2 className="text-lg font-extrabold">{m.tests.placement}</h2>
          <p className="text-ink-muted">{api.capabilities.placement ? m.tests.placementSub : m.onboarding.placementUnavailable}</p>
        </div>
        {api.capabilities.placement && (
          <Button
            loading={starting}
            onClick={async () => {
              setStarting(true);
              setError(null);
              try {
                router.push(`/session/${(await api.startPlacement()).id}`);
              } catch (e) {
                setError(e);
                setStarting(false);
              }
            }}
          >
            {m.common.start}
          </Button>
        )}
      </Card>
      {error != null && (
        <Alert tone="danger" live>
          {errorMessage(error, m)}
        </Alert>
      )}
      {tests.length > 0 ? (
        <ol className="flex flex-col gap-3">
          {tests.map((t, i) => (
            <LessonNode key={t.id} lesson={t} index={i * 4} current={false} />
          ))}
        </ol>
      ) : api.mode === "http" ? (
        <NotAvailable />
      ) : (
        <EmptyState icon={<ClipboardCheck aria-hidden />} title={m.tests.empty} />
      )}
    </div>
  );
}
