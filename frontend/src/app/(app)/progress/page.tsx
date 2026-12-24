"use client";

import { BookCheck, Flame, LibraryBig, ListChecks, Target, Zap } from "lucide-react";
import { LearningProfileCard } from "@/components/learn/learning-profile";
import { Card, CardTitle, ErrorState, PageLoading, ProgressBar, SectionHeading } from "@/components/ui";
import { useI18n } from "@/i18n/provider";
import { cn } from "@/lib/cn";
import { useQuery } from "@/lib/hooks/use-query";
import { useApi } from "@/providers/api";

function Stat({ icon, label, value }: { icon: React.ReactNode; label: string; value: string | null }) {
  return (
    <Card className="flex items-center gap-3" padded={false}>
      <span className="ml-4 flex size-11 shrink-0 items-center justify-center rounded-full bg-surface-muted [&_svg]:size-6">{icon}</span>
      <div className="min-w-0 py-4 pr-4">
        <p className="text-xs font-bold text-ink-subtle uppercase">{label}</p>
        <p className="text-xl font-black">{value ?? "—"}</p>
      </div>
    </Card>
  );
}

export default function ProgressPage() {
  const { m, f, formatDate } = useI18n();
  const api = useApi();
  const q = useQuery(() => api.progress(), [api]);
  const profile = useQuery(() => (api.capabilities.adaptive ? api.learningProfile().catch(() => null) : Promise.resolve(null)), [api]);
  if (q.error) return <ErrorState error={q.error} onRetry={q.reload} />;
  if (!q.data) return <PageLoading />;
  const p = q.data;
  const max = Math.max(1, ...p.activity.map((a) => a.xp));
  return (
    <div className="flex flex-col gap-6">
      <SectionHeading title={m.progress.title} />
      <div className="grid grid-cols-2 gap-3 lg:grid-cols-3">
        <Stat icon={<Zap className="text-xp" aria-hidden />} label={m.home.totalXp} value={String(p.totalXp)} />
        <Stat icon={<Flame className="text-streak" aria-hidden />} label={m.home.streak} value={f(m.common.days, { n: p.streak.current })} />
        <Stat icon={<BookCheck className="text-success" aria-hidden />} label={m.progress.lessonsCompleted} value={String(p.lessonsCompleted)} />
        <Stat
          icon={<ListChecks className="text-accent" aria-hidden />}
          label={m.progress.questionsAnswered}
          value={p.questionsAnswered === null ? null : String(p.questionsAnswered)}
        />
        <Stat
          icon={<Target className="text-brand" aria-hidden />}
          label={m.progress.accuracy}
          value={p.accuracy === null ? null : f(m.common.percent, { n: Math.round(p.accuracy * 100) })}
        />
        <Stat
          icon={<LibraryBig className="text-info" aria-hidden />}
          label={m.progress.wordsLearned}
          value={p.wordsLearned === null ? null : String(p.wordsLearned)}
        />
      </div>

      {profile.data && <LearningProfileCard profile={profile.data} />}

      <Card>
        <CardTitle>{m.progress.activity}</CardTitle>
        <ol className="mt-4 grid max-w-sm grid-cols-7 gap-1.5" aria-label={m.progress.activity}>
          {p.activity.map((a) => {
            const level = a.xp === 0 ? 0 : Math.ceil((a.xp / max) * 3);
            const label = f(m.progress.activityDay, { date: formatDate(a.date, { day: "numeric", month: "short" }), xp: a.xp });
            return (
              <li
                key={a.date}
                title={label}
                aria-label={label}
                className={cn("aspect-square rounded-md", ["bg-surface-sunken", "bg-success/35", "bg-success/65", "bg-success"][level])}
              />
            );
          })}
        </ol>
      </Card>

      <Card>
        <CardTitle>{m.progress.levels}</CardTitle>
        <ul className="mt-4 flex flex-col gap-4">
          {p.levels.map((l) => (
            <li key={l.cefr}>
              <div className="mb-1 flex items-baseline justify-between gap-2">
                <span className="font-black">{l.cefr}</span>
                <span className="text-sm text-ink-muted">
                  {l.contentAvailable ? f(m.path.levelProgress, { done: l.completed, total: l.total }) : m.progress.notAvailable}
                </span>
              </div>
              <ProgressBar value={l.completed} max={Math.max(1, l.total)} label={`${l.cefr}: ${l.completed}/${l.total}`} tone="success" />
            </li>
          ))}
        </ul>
      </Card>
    </div>
  );
}
