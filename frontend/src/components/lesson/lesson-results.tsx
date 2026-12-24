"use client";

import { Flame, Target, Trophy, Zap } from "lucide-react";
import { Alert, Button, ButtonLink, Card } from "@/components/ui";
import { useI18n } from "@/i18n/provider";
import type { LessonResult } from "@/lib/api";
import { useApi } from "@/providers/api";
import { SpeakingCard } from "./speaking-card";

function Stat({ icon, label, value, tone }: { icon: React.ReactNode; label: string; value: string; tone: string }) {
  return (
    <Card className="flex flex-col items-center gap-1 px-3 py-4 text-center" padded={false}>
      <span className={`[&_svg]:size-7 ${tone}`}>{icon}</span>
      <span className="text-xs font-bold text-ink-subtle uppercase">{label}</span>
      <span className="text-xl font-black">{value}</span>
    </Card>
  );
}

export function LessonResults({ result, onRetry }: { result: LessonResult; onRetry?: () => void }) {
  const { m, f, locale } = useI18n();
  const api = useApi();
  const pct = Math.round(result.accuracy * 100);
  const title =
    result.mode === "listening"
      ? locale === "ru"
        ? "Аудирование завершено"
        : "Dinleme çalışması tamamlandı"
      : result.mode === "dialogue"
        ? locale === "ru"
          ? "Диалог завершён"
          : "Diyalog tamamlandı"
        : result.mode === "placement"
          ? m.results.placementTitle
          : result.mode === "review"
            ? m.results.reviewTitle
            : result.mode === "vocabulary"
              ? m.results.vocabularyTitle
              : result.mode === "daily"
                ? m.learning.dailyResultTitle
                : result.passed
                  ? m.results.title
                  : m.results.failedTitle;
  return (
    <main id="main" className="mx-auto flex min-h-dvh w-full max-w-xl flex-col gap-6 px-4 py-10">
      <div className="flex flex-col items-center gap-3 text-center">
        <span
          className={`flex size-24 animate-pop items-center justify-center rounded-full ${result.passed || result.mode !== "lesson" ? "bg-success-soft text-success" : "bg-warning-soft text-warning"}`}
        >
          {result.mode === "placement" ? <Target className="size-12" aria-hidden /> : <Trophy className="size-12" aria-hidden />}
        </span>
        <h1 className="text-3xl font-extrabold tracking-tight">{title}</h1>
        {result.placement && <p className="text-lg font-semibold">{f(m.results.placementLevel, { cefr: result.placement.cefr })}</p>}
        {result.mode === "lesson" && !result.passed && <p className="text-ink-muted">{m.results.passHint}</p>}
      </div>

      <div className="grid grid-cols-3 gap-3">
        <Stat icon={<Target aria-hidden />} label={m.results.accuracy} value={f(m.common.percent, { n: pct })} tone="text-accent" />
        <Stat icon={<Zap aria-hidden />} label={m.results.xpEarned} value={`+${result.xpEarned}`} tone="text-xp" />
        <Stat icon={<Flame aria-hidden />} label={m.results.streak} value={String(result.streak.current)} tone="text-streak" />
      </div>
      {result.placement && (
        <Alert
          tone="info"
          action={
            result.placement.startLessonId ? (
              <ButtonLink href={`/lesson/${result.placement.startLessonId}`} size="sm" variant="secondary">
                {m.results.placementStart}
              </ButtonLink>
            ) : undefined
          }
        >
          {m.results.placementDiagnostic}
        </Alert>
      )}
      {result.mode !== "lesson" && <Alert tone="info">{m.results.practiceNoXp}</Alert>}
      {!!result.excludedActivities && <Alert tone="info">{f(m.results.excludedActivities, { n: result.excludedActivities })}</Alert>}
      {!!result.skippedActivities && <Alert tone="info">{f(m.results.skippedActivities, { n: result.skippedActivities })}</Alert>}
      {result.streak.extendedToday && <Alert tone="success">{m.results.streakExtended}</Alert>}
      {result.dailyGoal.earnedXp >= result.dailyGoal.targetXp && result.dailyGoal.targetXp > 0 && <Alert tone="success">{m.results.dailyGoalDone}</Alert>}

      {result.mode === "lesson" && result.lessonId && api.capabilities.adaptive && <SpeakingCard lessonId={result.lessonId} />}

      <section aria-labelledby="mistakes-title" className="flex flex-col gap-3">
        <h2 id="mistakes-title" className="text-lg font-extrabold">
          {m.results.mistakesTitle}
        </h2>
        {result.mistakes.length === 0 ? (
          <p className="text-ink-muted">{m.results.noMistakes}</p>
        ) : (
          <ul className="flex flex-col gap-3">
            {result.mistakes.map((mk) => (
              <li key={mk.questionId} className="rounded-card border border-line bg-surface p-4">
                <p className="font-semibold break-words">{mk.prompt}</p>
                <p className="mt-2 text-sm">
                  <span className="font-bold text-ink-muted">{m.lesson.yourAnswer}: </span>
                  <span lang="en" className="text-danger-ink line-through decoration-danger/50 dark:text-danger">
                    {mk.submitted || "—"}
                  </span>
                </p>
                {mk.canonical && (
                  <p className="text-sm">
                    <span className="font-bold text-ink-muted">{m.lesson.correctAnswer}: </span>
                    <span lang="en" className="font-bold">
                      {mk.canonical}
                    </span>
                  </p>
                )}
                {mk.explanation && <p className="mt-1 text-sm text-ink-muted">{mk.explanation}</p>}
              </li>
            ))}
          </ul>
        )}
      </section>

      <div className="mt-auto flex flex-col gap-3 sm:flex-row-reverse">
        {result.next && (
          <ButtonLink href={`/lesson/${result.next.lessonId}`} size="lg" block>
            {m.results.next}
          </ButtonLink>
        )}
        {onRetry && result.mode === "lesson" && (
          <Button variant="secondary" size="lg" block onClick={onRetry}>
            {m.results.retry}
          </Button>
        )}
        <ButtonLink href="/home" variant={result.next ? "ghost" : "primary"} size="lg" block>
          {m.results.backHome}
        </ButtonLink>
      </div>
    </main>
  );
}
