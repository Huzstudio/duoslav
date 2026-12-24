"use client";

import { CheckCircle2, Circle } from "lucide-react";
import { useRouter } from "next/navigation";
import { useState } from "react";
import { Alert, Button, ButtonLink, Card, errorMessage } from "@/components/ui";
import { useI18n } from "@/i18n/provider";
import type { DailyPlan } from "@/lib/api";
import { cn } from "@/lib/cn";
import { useApi } from "@/providers/api";

type Step = { key: string; title: string; detail: string; done: boolean };

/**
 * "Today's study": the backend's plan (new lesson, then mixed practice) with a single button
 * that opens the first unfinished step, so the learner never has to decide what to study.
 */
export function TodayCard({ plan }: { plan: DailyPlan }) {
  const { m, f } = useI18n();
  const api = useApi();
  const router = useRouter();
  const [starting, setStarting] = useState(false);
  const [error, setError] = useState<unknown>(null);
  const practice = plan.practice;
  const lessonDone = plan.lessonCompletedToday || !plan.lesson;
  const practiceDone = practice.completedToday || (practice.availableItems === 0 && !practice.activeSessionId);
  const steps: Step[] = [
    {
      key: "lesson",
      title: plan.lesson?.inProgress ? m.learning.stepLessonResume : m.learning.stepLesson,
      detail: plan.lesson ? `${plan.lesson.levelCefr} · ${plan.lesson.title}` : m.home.allDone,
      done: lessonDone,
    },
    {
      key: "practice",
      title: m.learning.stepPractice,
      detail: practice.availableItems > 0 ? f(m.learning.stepPracticeItems, { n: practice.availableItems }) : m.learning.stepPracticeEmpty,
      done: practiceDone,
    },
  ];
  const startedToday = plan.lessonCompletedToday || practice.completedToday || !!practice.activeSessionId || !!plan.lesson?.inProgress;
  const label = startedToday ? m.learning.todayContinue : m.learning.todayStart;

  const startPractice = async () => {
    setStarting(true);
    setError(null);
    try {
      const s = await api.startDaily();
      router.push(`/session/${s.id}`);
    } catch (e) {
      setError(e);
      setStarting(false);
    }
  };

  let action: React.ReactNode;
  if (!lessonDone && plan.lesson) {
    action = (
      <ButtonLink href={`/lesson/${plan.lesson.lessonId}`} size="lg" block className="sm:w-auto sm:self-start">
        {label}
      </ButtonLink>
    );
  } else if (practice.activeSessionId) {
    action = (
      <ButtonLink href={`/session/${practice.activeSessionId}`} size="lg" block className="sm:w-auto sm:self-start">
        {label}
      </ButtonLink>
    );
  } else if (!practiceDone) {
    action = (
      <Button size="lg" block className="sm:w-auto sm:self-start" onClick={() => void startPractice()} loading={starting}>
        {label}
      </Button>
    );
  } else {
    action = (
      <>
        <p className="font-semibold">{m.learning.allDone}</p>
        {plan.lesson && (
          <ButtonLink href={`/lesson/${plan.lesson.lessonId}`} variant="secondary" className="sm:w-auto sm:self-start">
            {m.learning.extraPractice}
          </ButtonLink>
        )}
      </>
    );
  }

  return (
    <Card className="flex flex-col gap-5">
      <h2 className="text-xl font-extrabold">{m.learning.todayTitle}</h2>
      <ol className="flex flex-col gap-3">
        {steps.map((s) => (
          <li key={s.key} className="flex items-start gap-3">
            {s.done ? (
              <CheckCircle2 className="mt-0.5 size-6 shrink-0 text-success" aria-label={m.learning.stepDone} />
            ) : (
              <Circle className="mt-0.5 size-6 shrink-0 text-ink-subtle" aria-hidden />
            )}
            <div className="min-w-0">
              <p className={cn("font-bold", s.done && "text-ink-muted")}>{s.title}</p>
              <p className="text-sm break-words text-ink-muted">{s.detail}</p>
            </div>
          </li>
        ))}
      </ol>
      {plan.prerequisiteGaps.length > 0 && (
        <Alert tone="info">{f(m.learning.prerequisiteHint, { topics: plan.prerequisiteGaps.map((g) => g.title).join(", ") })}</Alert>
      )}
      {action}
      {error != null && (
        <Alert tone="danger" live>
          {errorMessage(error, m)}
        </Alert>
      )}
    </Card>
  );
}
