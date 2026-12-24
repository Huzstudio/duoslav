"use client";

import { CheckCircle2, ClipboardCheck, Flag, MinusCircle, SkipForward, XCircle } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { StudyLanguagePicker, StudyTranslations, type StudyLanguage } from "@/components/media/study-translations";
import { SpeakButton } from "@/components/media/speak-button";
import { Button } from "@/components/ui";
import { SpeakingFeedbackView } from "./speaking-feedback";
import { useI18n } from "@/i18n/provider";
import type { Assessment } from "@/lib/api";
import { cn } from "@/lib/cn";

const look = {
  correct: { icon: CheckCircle2, box: "bg-success-soft border-success/40", ink: "text-success-ink dark:text-success", button: "success" as const },
  accepted_with_guidance: {
    icon: CheckCircle2,
    box: "bg-success-soft border-success/40",
    ink: "text-success-ink dark:text-success",
    button: "success" as const,
  },
  partial: { icon: MinusCircle, box: "bg-warning-soft border-warning/40", ink: "text-warning-ink dark:text-warning", button: "primary" as const },
  incorrect: { icon: XCircle, box: "bg-danger-soft border-danger/40", ink: "text-danger-ink dark:text-danger", button: "danger" as const },
  self_review: { icon: ClipboardCheck, box: "bg-info-soft border-info/40", ink: "text-info-ink dark:text-info", button: "primary" as const },
  skipped: { icon: SkipForward, box: "bg-surface-muted border-line", ink: "text-ink-muted", button: "primary" as const },
};

/**
 * Assessment feedback from the backend. Shows the learner's own answer exactly as typed,
 * the standard spelling as non-penalising guidance when the answer was accepted, and the
 * explanation. Verdict is expressed with icon + heading + colour.
 */
export function FeedbackPanel({
  assessment,
  onContinue,
  onReport,
  continueLabel,
  speak,
}: {
  assessment: Assessment;
  onContinue: () => void;
  onReport?: () => void;
  continueLabel: string;
  /** A vocabulary answer to hear after checking (reading, writing and listening together). */
  speak?: string;
}) {
  const { m, f, locale } = useI18n();
  const [studyLanguage, setStudyLanguage] = useState<StudyLanguage>(locale);
  const l = look[assessment.verdict];
  const Icon = l.icon;
  const btn = useRef<HTMLButtonElement>(null);
  useEffect(() => {
    btn.current?.focus({ preventScroll: true });
  }, []);
  const accepted = assessment.verdict === "correct" || assessment.verdict === "accepted_with_guidance";
  // Matching and word-bank items are marked in place; the explanation lists the full key.
  const multi = !!assessment.itemResults;
  const showCanonical = !multi && assessment.canonical && (assessment.verdict === "incorrect" || assessment.verdict === "partial");
  const others = assessment.acceptedAnswers.filter((a) => a !== assessment.canonical);
  const guidance = assessment.guidance.filter((g) => g !== "capitalization" && g !== "punctuation");

  return (
    <section aria-labelledby="feedback-title" className={cn("animate-rise border-t-2 px-4 pt-4 pb-[max(1rem,env(safe-area-inset-bottom))]", l.box)}>
      <div className="mx-auto flex max-w-2xl flex-col gap-3">
        {assessment.studyItem && (
          <div className="flex flex-col gap-2">
            <SpeakButton text={assessment.studyItem.en} />
            <StudyLanguagePicker value={studyLanguage} onChange={setStudyLanguage} />
            <StudyTranslations item={assessment.studyItem} language={studyLanguage} />
          </div>
        )}
        <div className="flex items-center gap-3">
          <Icon className={cn("size-8 shrink-0", l.ink)} aria-hidden />
          <h2 id="feedback-title" role="status" className={cn("text-xl font-extrabold", l.ink)}>
            {m.lesson.verdict[assessment.verdict]}
          </h2>
          {speak && (
            <span className="ml-auto flex items-center gap-1 font-bold" lang="en">
              {speak}
              <SpeakButton text={speak} />
            </span>
          )}
        </div>
        <div className="max-h-[38dvh] space-y-3 overflow-y-auto text-ink">
          {assessment.submitted && !multi && assessment.verdict !== "self_review" && (
            <p>
              <span className="text-sm font-bold text-ink-muted">{m.lesson.yourAnswer}: </span>
              <span lang="en" className={cn("font-semibold break-words whitespace-pre-line", !accepted && "line-through decoration-danger/60 decoration-2")}>
                {assessment.submitted}
              </span>
            </p>
          )}
          {showCanonical && (
            <p>
              <span className="text-sm font-bold text-ink-muted">{m.lesson.correctAnswer}: </span>
              <span lang="en" className="font-bold break-words whitespace-pre-line">
                {assessment.canonical}
              </span>
            </p>
          )}
          {accepted &&
            guidance.map((g) => (
              <p key={g} className="rounded-control bg-surface/70 px-3 py-2 text-sm">
                {f(m.lesson.guidance[g], { canonical: assessment.canonical ?? "" })}
              </p>
            ))}
          {assessment.errorHint && (
            <p className="rounded-control bg-surface/70 px-3 py-2 text-sm font-semibold">
              {assessment.errorType && <span className="mr-1 font-black">{m.learning.errorTypes[assessment.errorType]}:</span>}
              {assessment.errorHint}
            </p>
          )}
          {assessment.speakingFeedback && <SpeakingFeedbackView feedback={assessment.speakingFeedback} />}
          {assessment.explanation && !assessment.speakingFeedback && <p className="whitespace-pre-line text-ink-muted">{assessment.explanation}</p>}
          {(assessment.verdict === "incorrect" || assessment.verdict === "partial") && others.length > 0 && (
            <p className="text-sm">
              <span className="font-bold text-ink-muted">{m.lesson.otherAnswers}: </span>
              <span lang="en">{others.join(" · ")}</span>
            </p>
          )}
          {assessment.verdict === "self_review" && (
            <>
              {assessment.sample && (
                <div>
                  <p className="text-sm font-bold text-ink-muted">{m.lesson.sample}</p>
                  <p lang="en" className="font-semibold">
                    {assessment.sample}
                  </p>
                </div>
              )}
              {!!assessment.checklist?.length && (
                <div>
                  <p className="text-sm font-bold text-ink-muted">{m.lesson.checklist}</p>
                  <ul className="list-disc pl-5">
                    {assessment.checklist.map((c) => (
                      <li key={c}>{c}</li>
                    ))}
                  </ul>
                </div>
              )}
            </>
          )}
        </div>
        <div className="flex items-center justify-between gap-3">
          {onReport ? (
            <Button variant="ghost" size="sm" onClick={onReport}>
              <Flag className="size-4" aria-hidden /> {m.lesson.report}
            </Button>
          ) : (
            <span />
          )}
          <Button ref={btn} variant={l.button} size="lg" className="min-w-40" onClick={onContinue}>
            {continueLabel}
          </Button>
        </div>
      </div>
    </section>
  );
}
