"use client";

import { BookMarked, Search } from "lucide-react";
import { useRouter } from "next/navigation";
import { useDeferredValue, useState } from "react";
import { SpeakButton } from "@/components/media/speak-button";
import { StudyLanguagePicker, StudyTranslations, type StudyLanguage } from "@/components/media/study-translations";
import { VocabularyGroups } from "@/components/learn/vocabulary-groups";
import { NotAvailable } from "@/components/shell/not-available";
import { Alert, Badge, Button, EmptyState, errorMessage, ErrorState, Input, PageLoading, ProgressBar, SectionHeading, Switch } from "@/components/ui";
import { useI18n } from "@/i18n/provider";
import { isApiError } from "@/lib/api/errors";
import { useQuery } from "@/lib/hooks/use-query";
import { useApi } from "@/providers/api";

export default function VocabularyPage() {
  const { m, f, locale } = useI18n();
  const [studyLanguage, setStudyLanguage] = useState<StudyLanguage>(locale);
  const api = useApi();
  const [search, setSearch] = useState("");
  const [dueOnly, setDueOnly] = useState(false);
  const term = useDeferredValue(search);
  const supported = api.capabilities.vocabulary;
  const router = useRouter();
  const [starting, setStarting] = useState(false);
  const [startError, setStartError] = useState<unknown>(null);
  const practise = async () => {
    setStarting(true);
    setStartError(null);
    try {
      router.push(`/session/${(await api.startVocabularyPractice()).id}`);
    } catch (e) {
      setStartError(e);
      setStarting(false);
    }
  };
  const q = useQuery(() => (supported ? api.vocabulary({ search: term, dueOnly }) : Promise.resolve(null)), [api, term, dueOnly, supported]);

  if (!supported)
    return (
      <div className="flex flex-col gap-6">
        <SectionHeading title={m.vocabulary.title} description={m.vocabulary.sub} />
        <NotAvailable />
      </div>
    );

  return (
    <div className="flex flex-col gap-6">
      <SectionHeading
        title={m.vocabulary.title}
        description={m.vocabulary.sub}
        action={
          <Button onClick={() => void practise()} loading={starting}>
            {m.vocabulary.practice}
          </Button>
        }
      />
      {api.capabilities.adaptive && <VocabularyGroups />}
      {startError != null && (
        <Alert tone={isApiError(startError) && startError.code === "nothing_due" ? "info" : "danger"} live>
          {isApiError(startError) && startError.code === "nothing_due" ? m.vocabulary.nothingDue : errorMessage(startError, m)}
        </Alert>
      )}
      <div className="flex flex-col gap-2">
        <label className="relative block">
          <span className="sr-only">{m.vocabulary.search}</span>
          <Search className="pointer-events-none absolute top-1/2 left-4 size-5 -translate-y-1/2 text-ink-subtle" aria-hidden />
          <Input type="search" value={search} onChange={(e) => setSearch(e.target.value)} placeholder={m.vocabulary.search} className="pl-12" />
        </label>
        <Switch checked={dueOnly} onChange={setDueOnly} label={m.vocabulary.dueOnly} />
      </div>
      {q.data?.items.some((v) => v.studyItems?.length) && (
        <>
          <StudyLanguagePicker value={studyLanguage} onChange={setStudyLanguage} />
          <p className="text-sm text-ink-muted">{m.study.note}</p>
        </>
      )}
      {q.error ? (
        <ErrorState error={q.error} onRetry={q.reload} />
      ) : !q.data ? (
        <PageLoading />
      ) : q.data.items.length === 0 ? (
        <EmptyState icon={<BookMarked aria-hidden />} title={term ? f(m.vocabulary.emptySearch, { q: term }) : m.vocabulary.empty} />
      ) : (
        <>
          <p className="text-sm font-semibold text-ink-muted" aria-live="polite">
            {f(m.vocabulary.count, { n: q.data.total })}
          </p>
          <ul className="grid gap-3 sm:grid-cols-2">
            {q.data.items.map((v) => (
              <li key={v.id} className="flex flex-col gap-2 rounded-card border border-line bg-surface p-4">
                <div className="flex items-start justify-between gap-2">
                  <p lang="en" className="text-lg font-extrabold break-words">
                    {v.word}
                  </p>
                  <SpeakButton text={v.word} />
                  <Badge tone="brand">{v.levelCefr}</Badge>
                </div>
                {v.studyItems?.length ? (
                  <StudyTranslations item={v.studyItems.find((i) => i.kind === "vocabulary")} language={studyLanguage} />
                ) : (
                  <p className="text-ink-muted">{v.meaning}</p>
                )}
                {v.example && (
                  <p lang="en" className="text-sm italic">
                    {v.example}
                  </p>
                )}
                <StudyTranslations item={v.studyItems?.find((i) => i.kind === "vocabulary_example")} language={studyLanguage} />
                {v.collocations && (
                  <p className="text-sm">
                    <span className="font-bold text-ink-muted">{m.vocabulary.collocations}: </span>
                    <span lang="en">{v.collocations}</span>
                  </p>
                )}
                {v.note && (
                  <p className="text-sm">
                    <span className="font-bold text-ink-muted">{m.vocabulary.note}: </span>
                    {v.note}
                  </p>
                )}
                <div className="mt-auto pt-1">
                  <ProgressBar value={v.strength} max={1} label={`${m.vocabulary.strength}: ${Math.round(v.strength * 100)}%`} tone="success" className="h-2" />
                  <p className="mt-1 text-xs text-ink-subtle">{f(m.vocabulary.fromLesson, { lesson: v.lessonTitle })}</p>
                </div>
              </li>
            ))}
          </ul>
        </>
      )}
    </div>
  );
}
