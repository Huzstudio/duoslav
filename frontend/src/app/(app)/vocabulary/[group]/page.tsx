"use client";

import { useParams, useRouter } from "next/navigation";
import { useState } from "react";
import { StudyLanguagePicker, StudyTranslations, type StudyLanguage } from "@/components/media/study-translations";
import { SpeakButton } from "@/components/media/speak-button";
import { Alert, Badge, Button, errorMessage, ErrorState, PageLoading, SectionHeading } from "@/components/ui";
import { useI18n } from "@/i18n/provider";
import type { WordStatus } from "@/lib/api";
import { useQuery } from "@/lib/hooks/use-query";
import { useApi } from "@/providers/api";

const statusTone: Record<WordStatus, "neutral" | "warning" | "success"> = { new: "neutral", learning: "warning", learned: "success" };

/** One word group: read and listen to each card, then study the group in stages. */
export default function VocabularyGroupPage() {
  const { group } = useParams<{ group: string }>();
  const { m, f, locale } = useI18n();
  const [studyLanguage, setStudyLanguage] = useState<StudyLanguage>(locale);
  const api = useApi();
  const router = useRouter();
  const q = useQuery(() => api.vocabularyGroup(group), [api, group]);
  const [starting, setStarting] = useState(false);
  const [error, setError] = useState<unknown>(null);
  if (q.error) return <ErrorState error={q.error} onRetry={q.reload} />;
  if (!q.data) return <PageLoading />;
  const study = async () => {
    setStarting(true);
    setError(null);
    try {
      router.push(`/session/${(await api.startVocabularyGroup(group)).id}`);
    } catch (e) {
      setError(e);
      setStarting(false);
    }
  };
  return (
    <div className="flex flex-col gap-6">
      <SectionHeading title={`${q.data.levelCefr} · ${f(m.vocabulary.groupTitle, { n: group.split("-").pop() ?? "" })}`} description={m.vocabulary.groupSub} />
      {q.data.words.some((w) => w.studyItems?.length) && (
        <>
          <StudyLanguagePicker value={studyLanguage} onChange={setStudyLanguage} />
          <p className="text-sm text-ink-muted">{m.study.note}</p>
        </>
      )}
      <ol className="flex flex-col gap-3">
        {q.data.words.map((w) => (
          <li key={w.id} className="flex flex-col gap-1 rounded-card border border-line bg-surface p-4">
            <div className="flex items-center justify-between gap-2">
              <div className="flex min-w-0 items-center gap-1">
                <p lang="en" className="text-lg font-extrabold break-words">
                  {w.word}
                </p>
                <SpeakButton text={w.word} />
              </div>
              <Badge tone={statusTone[w.status]}>{m.vocabulary.status[w.status]}</Badge>
            </div>
            {w.studyItems?.length ? (
              <StudyTranslations item={w.studyItems.find((i) => i.kind === "vocabulary")} language={studyLanguage} />
            ) : (
              <p className="text-ink-muted">{w.meaning}</p>
            )}
            {w.example && (
              <div className="flex items-center gap-1">
                <p lang="en" className="text-sm italic">
                  {w.example}
                </p>
                <SpeakButton text={w.example} />
              </div>
            )}
            <StudyTranslations item={w.studyItems?.find((i) => i.kind === "vocabulary_example")} language={studyLanguage} />
            {w.exampleTranslation && <p className="text-sm text-ink-muted">{w.exampleTranslation}</p>}
            {w.collocations && (
              <p className="text-sm">
                <span className="font-bold text-ink-muted">{m.vocabulary.collocations}: </span>
                <span lang="en">{w.collocations}</span>
              </p>
            )}
            {w.note && (
              <p className="text-sm">
                <span className="font-bold text-ink-muted">{m.vocabulary.note}: </span>
                {w.note}
              </p>
            )}
          </li>
        ))}
      </ol>
      <p className="text-xs text-ink-subtle">{m.vocabulary.deviceVoiceNote}</p>
      {error != null && (
        <Alert tone="danger" live>
          {errorMessage(error, m)}
        </Alert>
      )}
      <div className="sticky bottom-[calc(4rem+env(safe-area-inset-bottom))] -mx-4 bg-canvas/95 px-4 py-3 backdrop-blur lg:bottom-0">
        <Button size="lg" block onClick={() => void study()} loading={starting}>
          {f(m.vocabulary.studyGroup, { n: q.data.words.length })}
        </Button>
      </div>
    </div>
  );
}
