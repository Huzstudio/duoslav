"use client";

import { SpeakButton } from "@/components/media/speak-button";
import { useI18n } from "@/i18n/provider";
import type { SpeakingFeedback } from "@/lib/api";

/** At most three points, the model answer to hear and compare, and what was not judged. */
export function SpeakingFeedbackView({ feedback }: { feedback: SpeakingFeedback }) {
  const { m, f } = useI18n();
  return (
    <div className="flex flex-col gap-2">
      {feedback.issues.length === 0 ? (
        <p className="font-semibold">{m.speaking.noIssues}</p>
      ) : (
        <ul className="flex list-disc flex-col gap-1 pl-5">
          {feedback.issues.map((i) => (
            <li key={i.code}>{i.message}</li>
          ))}
        </ul>
      )}
      <p className="flex items-center gap-1">
        <span className="text-sm font-bold text-ink-muted">{m.speaking.model}: </span>
        <span lang="en" className="font-semibold">
          {feedback.modelAnswer}
        </span>
        <SpeakButton text={feedback.modelAnswer} />
      </p>
      <p className="text-xs text-ink-subtle">
        {feedback.wordsPerMinute !== null && `${f(m.speaking.wpm, { n: feedback.wordsPerMinute })} · `}
        {m.speaking.notAssessed}
      </p>
    </div>
  );
}
