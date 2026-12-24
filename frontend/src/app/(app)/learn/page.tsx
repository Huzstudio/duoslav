"use client";

import { Hourglass } from "lucide-react";
import { useState } from "react";
import { LessonNode } from "@/components/learn/lesson-node";
import { Badge, Card, EmptyState, ErrorState, PageLoading, ProgressBar, SectionHeading } from "@/components/ui";
import { useI18n } from "@/i18n/provider";
import { cn } from "@/lib/cn";
import { useQuery } from "@/lib/hooks/use-query";
import { useApi } from "@/providers/api";

export default function LearnPage() {
  const { m, f } = useI18n();
  const api = useApi();
  const q = useQuery(() => api.learningPath(), [api]);
  const [chosen, setChosen] = useState<string | null>(null);
  if (q.error) return <ErrorState error={q.error} onRetry={q.reload} />;
  if (!q.data) return <PageLoading />;

  const levels = q.data.levels;
  const lessons = levels.flatMap((l) => l.modules.flatMap((mod) => mod.lessons));
  const current = lessons.find((l) => l.status === "in_progress") ?? lessons.find((l) => l.status === "available");
  const currentLevel = levels.find((l) => l.modules.some((mod) => mod.lessons.some((x) => x.id === current?.id)));
  const levelId = chosen ?? currentLevel?.id ?? levels[0]?.id;
  const level = levels.find((l) => l.id === levelId);

  return (
    <div className="flex flex-col gap-6">
      <SectionHeading title={m.path.title} />
      <div role="tablist" aria-label={m.path.title} className="-mx-4 flex gap-2 overflow-x-auto px-4 pb-1 sm:mx-0 sm:flex-wrap sm:px-0">
        {levels.map((l) => {
          const all = l.modules.flatMap((x) => x.lessons);
          const done = all.filter((x) => x.status === "completed").length;
          const selected = l.id === levelId;
          return (
            <button
              key={l.id}
              role="tab"
              type="button"
              aria-selected={selected}
              aria-controls="level-panel"
              onClick={() => setChosen(l.id)}
              className={cn(
                "flex min-h-12 shrink-0 flex-col items-start rounded-control border-2 px-4 py-2 text-left transition-colors",
                selected ? "border-brand bg-brand-soft" : "border-line bg-surface hover:bg-surface-muted",
              )}
            >
              <span className="font-black">{l.cefr}</span>
              <span className="text-xs text-ink-muted">{l.contentAvailable ? `${done}/${all.length}` : m.path.comingSoon}</span>
            </button>
          );
        })}
      </div>

      {level && (
        <section id="level-panel" role="tabpanel" aria-label={level.cefr} className="flex flex-col gap-8">
          <Card className="bg-surface-muted">
            <div className="flex flex-wrap items-center gap-2">
              <Badge tone="brand">{level.cefr}</Badge>
              {level.title !== level.cefr && <h2 className="text-xl font-extrabold">{level.title}</h2>}
            </div>
            {level.description && <p className="mt-1 text-ink-muted">{level.description}</p>}
            {level.contentAvailable && (
              <LevelProgress
                done={level.modules.flatMap((x) => x.lessons).filter((x) => x.status === "completed").length}
                total={level.modules.flatMap((x) => x.lessons).length}
                label={m.path.levelProgress}
                f={f}
              />
            )}
          </Card>
          {!level.contentAvailable && <EmptyState icon={<Hourglass aria-hidden />} title={m.path.comingSoon} description={m.path.comingSoonSub} />}
          {level.modules.map((mod) => (
            <section key={mod.id} aria-labelledby={`mod-${mod.id}`} className="flex flex-col gap-4">
              <div className={`sticky top-14 z-10 -mx-4 bg-canvas/95 px-4 py-2 backdrop-blur lg:top-0 ${mod.title ? "" : "sr-only"}`}>
                <h3 id={`mod-${mod.id}`} className="font-extrabold text-ink-muted">
                  {mod.title || level.cefr}
                </h3>
                {mod.translationMissing && <p className="text-xs font-semibold text-warning-ink dark:text-warning">{m.path.translationMissing}</p>}
              </div>
              <ol className="flex flex-col gap-3">
                {mod.lessons.map((lesson, i) => (
                  <LessonNode key={lesson.id} lesson={lesson} index={i} current={lesson.id === current?.id} />
                ))}
              </ol>
            </section>
          ))}
        </section>
      )}
    </div>
  );
}

function LevelProgress({ done, total, label, f }: { done: number; total: number; label: string; f: (t: string, v: Record<string, number>) => string }) {
  const text = f(label, { done, total });
  return (
    <div className="mt-4">
      <ProgressBar value={done} max={total} label={text} tone="success" />
      <p className="mt-1 text-sm text-ink-muted">{text}</p>
    </div>
  );
}
