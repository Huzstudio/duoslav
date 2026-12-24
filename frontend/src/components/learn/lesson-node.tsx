"use client";

import { Check, Lock } from "lucide-react";
import Link from "next/link";
import { useId } from "react";
import { useI18n } from "@/i18n/provider";
import type { PathLesson } from "@/lib/api";
import { cn } from "@/lib/cn";
import { isAssessmentKind, KindIcon } from "./kind";

const offsets = [
  "sm:translate-x-0",
  "sm:translate-x-14",
  "sm:translate-x-20",
  "sm:translate-x-14",
  "sm:translate-x-0",
  "sm:-translate-x-14",
  "sm:-translate-x-20",
  "sm:-translate-x-14",
];

/** One stop on the learning path. Status is conveyed by icon, text and colour together. */
export function LessonNode({ lesson, index, current }: { lesson: PathLesson; index: number; current: boolean }) {
  const { m, f } = useI18n();
  const hintId = useId();
  const statusText = { completed: m.path.completed, in_progress: m.path.inProgress, available: m.path.available, locked: m.path.locked }[lesson.status];
  const big = isAssessmentKind(lesson.kind);
  const disc = cn(
    "relative flex shrink-0 items-center justify-center rounded-full border-b-[6px] transition-transform",
    big ? "size-20" : "size-16",
    lesson.status === "completed" && "border-success-ink bg-success text-ink-inverse dark:text-[#04140c]",
    (lesson.status === "available" || lesson.status === "in_progress") &&
      "border-brand-strong bg-brand text-ink-inverse group-hover:-translate-y-0.5 dark:text-[#1a0d06]",
    lesson.status === "locked" && "border-line-strong bg-surface-sunken text-ink-subtle",
    current && "ring-4 ring-brand/30 ring-offset-4 ring-offset-canvas",
  );
  const body = (
    <>
      <span className={disc}>
        {lesson.status === "completed" ? (
          <Check className={big ? "size-9" : "size-7"} aria-hidden />
        ) : lesson.status === "locked" ? (
          <Lock className={big ? "size-9" : "size-7"} aria-hidden />
        ) : (
          <KindIcon kind={lesson.kind} className={big ? "size-9" : "size-7"} />
        )}
        {current && <span className="absolute -top-2 -right-2 size-4 animate-ping rounded-full bg-brand/60 motion-reduce:hidden" aria-hidden />}
      </span>
      <span className="min-w-0 text-left">
        <span className="block font-extrabold break-words text-ink">{lesson.title}</span>
        <span className="mt-0.5 flex flex-wrap items-center gap-x-2 text-sm text-ink-muted">
          {lesson.kind && (
            <>
              <span>{m.path.kinds[lesson.kind]}</span>
              <span aria-hidden>·</span>
            </>
          )}
          <span className={cn("font-semibold", lesson.status === "completed" && "text-success-ink dark:text-success")}>{statusText}</span>
          {lesson.bestAccuracy !== null && lesson.status === "completed" && <span>· {f(m.path.best, { n: Math.round(lesson.bestAccuracy * 100) })}</span>}
        </span>
        {lesson.translationMissing && (
          <span className="mt-0.5 block text-xs font-semibold text-warning-ink dark:text-warning">{m.path.translationMissing}</span>
        )}
      </span>
    </>
  );
  const wrap = cn("group flex w-full max-w-sm items-center gap-4 rounded-card p-2 transition-transform", offsets[index % offsets.length]);
  if (lesson.status === "locked")
    return (
      <li className="flex justify-center">
        <div className={cn(wrap, "opacity-80")} aria-describedby={hintId}>
          {body}
          <span id={hintId} className="sr-only">
            {m.path.lockedHint}
          </span>
        </div>
      </li>
    );
  return (
    <li className="flex justify-center">
      <Link href={`/lesson/${lesson.id}`} className={wrap} aria-current={current ? "step" : undefined}>
        {body}
      </Link>
    </li>
  );
}
