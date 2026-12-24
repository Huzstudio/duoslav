"use client";

import { Flame, PlayCircle, RotateCcw, Zap } from "lucide-react";
import { handoffEmail } from "@/lib/email-handoff";
import { KindIcon } from "@/components/learn/kind";
import { TodayCard } from "@/components/learn/today-card";
import { Alert, Badge, ButtonLink, Card, ErrorState, PageLoading, ProgressBar, ProgressRing } from "@/components/ui";
import { useI18n } from "@/i18n/provider";
import { useQuery } from "@/lib/hooks/use-query";
import { useApi } from "@/providers/api";
import { useSession } from "@/providers/session";

export default function HomePage() {
  const { m, f } = useI18n();
  const api = useApi();
  const { user } = useSession();
  const q = useQuery(() => api.dashboard(), [api]);
  // The adaptive plan replaces the plain "next lesson" card; if it fails, the dashboard still works.
  const plan = useQuery(() => (api.capabilities.adaptive ? api.dailyPlan().catch(() => null) : Promise.resolve(null)), [api]);
  if (q.error) return <ErrorState error={q.error} onRetry={q.reload} />;
  if (!q.data || plan.loading) return <PageLoading />;
  const d = q.data;
  const goalRatio = d.dailyGoal.targetXp ? d.dailyGoal.earnedXp / d.dailyGoal.targetXp : 0;
  const next = d.nextLesson;

  return (
    <div className="flex flex-col gap-6">
      <div>
        <h1 className="text-2xl font-extrabold tracking-tight sm:text-3xl">
          {user?.displayName ? f(m.home.greeting, { name: user.displayName }) : m.home.greetingNoName}
        </h1>
        {d.level && (
          <p className="mt-1 text-ink-muted">
            {m.home.level}: <span className="font-bold text-ink">{d.level.cefr}</span> · {d.level.title}
          </p>
        )}
      </div>

      {user && !user.emailVerified && (
        <Alert
          tone="info"
          action={
            <ButtonLink href="/verify-email" onClick={() => handoffEmail(user.email)} variant="secondary" size="sm">
              {m.home.verifyEmailAction}
            </ButtonLink>
          }
        >
          {m.home.verifyEmail}
        </Alert>
      )}

      {/* With the adaptive plan, an unfinished lesson is its first step; no separate resume card. */}
      {d.resume && !plan.data ? (
        <Card className="flex flex-col gap-4 border-brand/40 bg-brand-soft sm:flex-row sm:items-center">
          <PlayCircle className="size-12 shrink-0 text-brand" aria-hidden />
          <div className="min-w-0 flex-1">
            <p className="text-sm font-bold text-brand-ink">{m.home.resume}</p>
            <h2 className="text-xl font-extrabold break-words">{d.resume.lessonTitle}</h2>
            <ProgressBar
              className="mt-3"
              value={d.resume.answered}
              max={d.resume.total}
              label={f(m.home.resumeProgress, { answered: d.resume.answered, total: d.resume.total })}
            />
            <p className="mt-1 text-sm text-ink-muted">{f(m.home.resumeProgress, { answered: d.resume.answered, total: d.resume.total })}</p>
          </div>
          <ButtonLink href={`/lesson/${d.resume.lessonId}`} size="lg">
            {m.common.continue}
          </ButtonLink>
        </Card>
      ) : plan.data ? (
        <TodayCard plan={plan.data} />
      ) : next ? (
        <Card className="flex flex-col gap-5">
          <div className="flex items-start gap-4">
            <span className="flex size-14 shrink-0 items-center justify-center rounded-card bg-brand text-ink-inverse shadow-press-brand dark:text-[#1a0d06]">
              <KindIcon kind={next.kind} className="size-7" />
            </span>
            <div className="min-w-0">
              <p className="text-sm font-bold text-ink-subtle">
                {m.home.nextLesson} · {next.levelCefr}
              </p>
              <h2 className="text-xl font-extrabold break-words">{next.title}</h2>
              {next.recall && <p className="mt-1 text-ink-muted">{next.recall}</p>}
              <div className="mt-2 flex flex-wrap gap-2">
                {next.kind && <Badge tone="brand">{m.path.kinds[next.kind]}</Badge>}
                <Badge>{f(m.common.questions, { n: next.questionCount })}</Badge>
                {next.translationMissing && <Badge tone="warning">{m.path.translationMissing}</Badge>}
              </div>
            </div>
          </div>
          <ButtonLink href={`/lesson/${next.id}`} size="lg" block className="sm:w-auto sm:self-start">
            {m.home.startLesson}
          </ButtonLink>
        </Card>
      ) : (
        <Card className="text-center">
          <p className="font-bold">{m.home.allDone}</p>
        </Card>
      )}

      <div className="grid gap-4 sm:grid-cols-3">
        <Card className="flex items-center gap-4">
          <ProgressRing value={goalRatio} label={f(m.home.goalProgress, { earned: d.dailyGoal.earnedXp, target: d.dailyGoal.targetXp })}>
            <Zap className="size-6 text-xp" aria-hidden />
          </ProgressRing>
          <div>
            <p className="text-sm font-bold text-ink-subtle">{m.home.dailyGoal}</p>
            <p className="text-lg font-extrabold">{f(m.home.goalProgress, { earned: d.dailyGoal.earnedXp, target: d.dailyGoal.targetXp })}</p>
            {goalRatio >= 1 && <p className="text-sm font-semibold text-success-ink dark:text-success">{m.home.goalDone}</p>}
          </div>
        </Card>
        <Card className="flex items-center gap-4">
          <span
            className={`flex size-16 items-center justify-center rounded-full ${d.streak.activeToday ? "bg-streak/15 text-streak" : "bg-surface-muted text-ink-subtle"}`}
          >
            <Flame className="size-8" aria-hidden />
          </span>
          <div>
            <p className="text-sm font-bold text-ink-subtle">{m.home.streak}</p>
            <p className="text-lg font-extrabold">{f(m.home.streakDays, { n: d.streak.current })}</p>
            {d.streak.current === 0 && <p className="text-sm text-ink-muted">{d.streak.longest > 0 ? m.home.streakComeback : m.home.streakZero}</p>}
          </div>
        </Card>
        <Card className="flex items-center gap-4">
          <span className="flex size-16 items-center justify-center rounded-full bg-accent-soft text-accent">
            <RotateCcw className="size-8" aria-hidden />
          </span>
          <div className="min-w-0">
            <p className="text-sm font-bold text-ink-subtle">{m.home.reviewsDue}</p>
            <p className="text-lg font-extrabold">{f(m.home.reviewsDueCount, { n: d.dueReviews })}</p>
            {d.dueReviews > 0 && (
              <ButtonLink href="/review" variant="link" size="sm">
                {m.home.reviewNow}
              </ButtonLink>
            )}
          </div>
        </Card>
      </div>

      <div className="flex flex-wrap items-center justify-between gap-3 rounded-card border border-line bg-surface-muted px-5 py-4">
        <p className="font-semibold">
          {m.home.totalXp}: <span className="text-xp">{f(m.common.xp, { n: d.totalXp })}</span>
        </p>
        <ButtonLink href="/learn" variant="secondary" size="sm">
          {m.home.openPath}
        </ButtonLink>
      </div>
    </div>
  );
}
