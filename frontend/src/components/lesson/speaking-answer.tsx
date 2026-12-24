"use client";
import { MicPractice } from "@/components/media/mic-practice";
import { useI18n } from "@/i18n/provider";
/** Local server transcription; learners can edit misrecognized words before checking. */
export function SpeakingAnswer({
  value,
  onChange,
  onDuration,
  locked,
}: {
  value: string;
  onChange: (value: string) => void;
  onDuration?: (ms: number) => void;
  locked: boolean;
}) {
  const { m } = useI18n();
  return (
    <div className="flex flex-col gap-3">
      <MicPractice sentence="" transcriptOnly onTranscript={onChange} onDuration={onDuration} disabled={locked} />
      <label className="flex flex-col gap-1">
        <span className="text-sm font-bold text-ink-subtle">{m.speaking.typeInstead}</span>
        <textarea
          lang="en"
          value={value}
          onChange={(e) => onChange(e.target.value)}
          readOnly={locked}
          rows={3}
          className="rounded-control border-2 border-line bg-surface px-4 py-3 text-lg text-ink focus-visible:border-brand"
        />
      </label>
    </div>
  );
}
