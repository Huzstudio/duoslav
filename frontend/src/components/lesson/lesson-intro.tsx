"use client";

import { useState } from "react";
import { AlertTriangle, ArrowRight, Ban, Lightbulb, X } from "lucide-react";
import { OfflineDownload } from "@/components/offline/download";
import { MicPractice } from "@/components/media/mic-practice";
import { StudyLanguagePicker, StudyTranslations, type StudyLanguage } from "@/components/media/study-translations";
import { SpeakButton } from "@/components/media/speak-button";
import { Alert, Badge, Button, ButtonLink, Card } from "@/components/ui";
import { useI18n } from "@/i18n/provider";
import { findStudyItem } from "@/lib/study";
import type { LessonDetail, StudyItem } from "@/lib/api";
import { KindIcon } from "@/components/learn/kind";

function Section({ title, children }: { title: string; children: React.ReactNode }) {
  return (
    <section className="flex flex-col gap-3">
      <h2 className="text-sm font-black tracking-wide text-ink-subtle uppercase">{title}</h2>
      {children}
    </section>
  );
}

/** Explanation shown before practice: rule, structure, examples, dialogue, mistakes and vocabulary. */
export function LessonIntro({ lesson, answered, starting, onStart }: { lesson: LessonDetail; answered: number; starting?: boolean; onStart: () => void }) {
  const { m, f } = useI18n();
  const copy = m.writing;
  const [hiddenReplies, setHiddenReplies] = useState(false);
  const x = lesson.explanation;
  const [studyLanguage, setStudyLanguage] = useState<StudyLanguage>(lesson.contentLocale);
  const studyItem = (kind: StudyItem["kind"], index: number, english?: string) => findStudyItem(x.studyItems, kind, index, english);
  const speakLine = x.examples[0]?.en ?? x.dialogue[0]?.replace(/^[A-Z][a-z]*:\s*/, "");
  return (
    <div className="flex min-h-dvh flex-col">
      <header className="sticky top-0 z-20 border-b border-line bg-canvas/95 backdrop-blur">
        <div className="mx-auto flex max-w-2xl items-center gap-3 px-4 py-3">
          <ButtonLink href="/learn" variant="ghost" size="icon" aria-label={m.lesson.exit}>
            <X className="size-6" aria-hidden />
          </ButtonLink>
          <p className="truncate font-bold text-ink-muted">{m.lesson.explanation}</p>
        </div>
      </header>
      <main id="main" className="mx-auto flex w-full max-w-2xl flex-1 flex-col gap-8 px-4 pt-6 pb-32">
        <div className="flex items-start gap-4">
          <span className="flex size-14 shrink-0 items-center justify-center rounded-card bg-brand-soft text-brand">
            <KindIcon kind={lesson.kind} className="size-7" />
          </span>
          <div className="min-w-0">
            <div className="flex flex-wrap gap-2">
              <Badge tone="brand">{lesson.levelCefr}</Badge>
              {lesson.kind && <Badge>{m.path.kinds[lesson.kind]}</Badge>}
              <Badge>{f(m.common.questions, { n: lesson.questionCount })}</Badge>
            </div>
            <h1 className="mt-2 text-2xl font-extrabold tracking-tight break-words sm:text-3xl">{lesson.title}</h1>
          </div>
        </div>

        <OfflineDownload lesson={lesson} />
        {lesson.translationMissing && <Alert tone="warning">{m.lesson.translationMissing}</Alert>}
        {(x.examples.length > 0 || x.dialogue.length > 0 || x.text.length > 0 || !!x.studyItems?.length) && (
          <Card className="flex flex-col gap-2">
            <p className="font-bold">{m.audio.kokoroVoice}</p>
            <p className="text-sm text-ink-muted">{m.audio.lessonNote}</p>
            <p className="text-xs text-ink-subtle">{m.audio.modelNote}</p>
            {!!x.studyItems?.length && (
              <>
                <StudyLanguagePicker value={studyLanguage} onChange={setStudyLanguage} />
                <p className="text-xs text-ink-muted">{m.study.note}</p>
              </>
            )}
          </Card>
        )}

        <Card className="border-brand/30 bg-brand-soft/60">
          <p className="flex gap-3 text-lg font-semibold">
            <Lightbulb className="mt-1 size-5 shrink-0 text-brand" aria-hidden />
            <span>{lesson.recall}</span>
          </p>
        </Card>

        {!!x.sources?.length && (
          <Section title={copy.sources}>
            <ul className="flex flex-col gap-2">
              {x.sources
                .filter((source) => source.url.startsWith("https://"))
                .map((source) => (
                  <li key={source.id}>
                    <a href={source.url} target="_blank" rel="noopener noreferrer" className="font-semibold text-brand-strong underline dark:text-brand-ink">
                      {source.publisher} — {source.title}
                    </a>
                    <p className="text-sm text-ink-muted">{source.use}</p>
                  </li>
                ))}
            </ul>
          </Section>
        )}
        {studyItem("explanation", 0) && (
          <Section title={m.lesson.explanation}>
            <StudyTranslations item={studyItem("explanation", 0)} language={studyLanguage} />
          </Section>
        )}
        {x.body && !studyItem("explanation", 0) && (
          <Section title={m.lesson.explanation}>
            <div className="space-y-3 leading-relaxed">
              {x.body
                .split(/\n{2,}|\n/)
                .filter((p) => p.trim())
                .map((p, i) => (
                  <p key={i}>{p}</p>
                ))}
            </div>
          </Section>
        )}
        {x.rule && !studyItem("explanation", 0) && (
          <Section title={m.lesson.rule}>
            <p className="leading-relaxed">{x.rule}</p>
          </Section>
        )}
        {x.use && (
          <Section title={m.lesson.use}>
            <p className="leading-relaxed">{x.use}</p>
          </Section>
        )}
        {x.form.length > 0 && (
          <Section title={m.lesson.form}>
            <div className="flex flex-col gap-2 rounded-card bg-surface-sunken p-4 font-semibold" lang="en">
              {x.form.map((line, i) => (
                <p key={i} className="break-words">
                  {line}
                </p>
              ))}
            </div>
          </Section>
        )}
        {x.tip && (
          <Section title={m.lesson.tip}>
            <p className="leading-relaxed">{x.tip}</p>
          </Section>
        )}
        {x.covers && (
          <Section title={m.lesson.covers}>
            <p className="leading-relaxed">{x.covers}</p>
          </Section>
        )}
        {x.text.length > 0 && (
          <Section title={m.lesson.reading}>
            <div className="space-y-3 leading-relaxed" lang="en">
              {x.text.map((p, i) => (
                <div key={i} className="flex flex-col items-start gap-1">
                  <p>{p}</p>
                  {/\p{L}|\p{N}/u.test(p) && (
                    <>
                      <SpeakButton text={p} />
                      <StudyTranslations item={studyItem("reading", i, p)} language={studyLanguage} />
                    </>
                  )}
                </div>
              ))}
            </div>
          </Section>
        )}
        {x.examples.length > 0 && (
          <Section title={m.lesson.examples}>
            <ul className="flex flex-col gap-2">
              {x.examples.map((e, i) => (
                <li key={i} className="rounded-control border border-line bg-surface px-4 py-3">
                  <p lang="en" className="font-semibold">
                    {e.en}
                  </p>
                  {!studyItem("example", i, e.en) && <p className="text-ink-muted">{e.translation}</p>}
                  <SpeakButton text={e.en} />
                  <StudyTranslations item={studyItem("example", i, e.en)} language={studyLanguage} />
                </li>
              ))}
            </ul>
          </Section>
        )}
        {x.dialogue.length > 0 && (
          <Section title={m.lesson.dialogue}>
            <p className="text-sm text-ink-muted">{copy.rehearse}</p>
            <Button variant="secondary" onClick={() => setHiddenReplies((value) => !value)} aria-pressed={hiddenReplies}>
              {hiddenReplies ? copy.reveal : copy.hide}
            </Button>
            <div className="flex flex-col gap-2" lang="en">
              {x.dialogue.map((line, i) => {
                const [who, ...rest] = line.split(":");
                const hasSpeaker = rest.length > 0 && who!.length <= 40;
                return (
                  <div key={i} className={`max-w-[85%] rounded-card px-4 py-2 ${i % 2 ? "self-end bg-accent-soft" : "self-start bg-surface-muted"}`}>
                    <p>
                      {hasSpeaker && <span className="mr-1 font-black">{who}:</span>}
                      {hiddenReplies && i % 2 ? copy.hidden : hasSpeaker ? rest.join(":").trim() : line}
                    </p>
                    <SpeakButton
                      text={hasSpeaker ? rest.join(":").trim() : line}
                      speaker={i % 2 ? "secondary" : "primary"}
                      label={hiddenReplies && i % 2 ? m.audio.play : undefined}
                    />
                    {!(hiddenReplies && i % 2) && <StudyTranslations item={studyItem("dialogue", i, line)} language={studyLanguage} />}
                  </div>
                );
              })}
            </div>
          </Section>
        )}
        {(x.mistakes.length > 0 || x.mistakeNote) && (
          <Section title={m.lesson.mistakes}>
            {x.mistakeNote && <p className="leading-relaxed">{x.mistakeNote}</p>}
            <ul className="flex flex-col gap-2">
              {x.mistakes.map((mk, i) => (
                <li key={i} className="rounded-control border border-line bg-surface px-4 py-3">
                  <p className="flex items-start gap-2" lang="en">
                    <AlertTriangle className="mt-1 size-4 shrink-0 text-danger" aria-hidden />
                    <span className="text-danger-ink line-through decoration-danger/50 dark:text-danger">{mk.wrong}</span>
                  </p>
                  <p className="flex items-start gap-2 font-semibold" lang="en">
                    <ArrowRight className="mt-1 size-4 shrink-0 text-success" aria-hidden />
                    {mk.right}
                  </p>
                  {mk.why && <p className="mt-1 text-sm text-ink-muted">{mk.why}</p>}
                </li>
              ))}
            </ul>
          </Section>
        )}
        {x.vocabulary.length > 0 && (
          <Section title={m.lesson.vocabulary}>
            <dl className="grid gap-2 sm:grid-cols-2">
              {x.vocabulary.map((v, i) => (
                <div key={i} className="rounded-control border border-line bg-surface px-4 py-3">
                  <dt lang="en" className="font-extrabold">
                    {v.word}
                  </dt>
                  {!studyItem("vocabulary", i, v.word) && <dd className="text-ink-muted">{v.meaning}</dd>}
                  <dd>
                    <StudyTranslations item={studyItem("vocabulary", i, v.word)} language={studyLanguage} />
                  </dd>
                  <dd>
                    <SpeakButton text={v.word} />
                  </dd>
                  {v.dictionaryUrl?.startsWith("https://") && (
                    <dd>
                      <a
                        href={v.dictionaryUrl}
                        target="_blank"
                        rel="noopener noreferrer"
                        className="text-sm font-semibold text-brand-strong underline dark:text-brand-ink"
                      >
                        {copy.dictionary}
                      </a>
                    </dd>
                  )}
                  {v.example && (
                    <dd lang="en" className="mt-1 text-sm italic">
                      {v.example}
                      <SpeakButton text={v.example} />
                      <StudyTranslations item={studyItem("vocabulary_example", i, v.example)} language={studyLanguage} />
                    </dd>
                  )}
                </div>
              ))}
            </dl>
          </Section>
        )}
        {!!lesson.writingTasks?.length && (
          <Section title={copy.title}>
            <p className="text-sm text-ink-muted">{copy.intro}</p>
            {lesson.writingTasks.map((task) => (
              <Card key={task.id} className="flex flex-col gap-3">
                <p>{task.prompt}</p>
                <ButtonLink variant="secondary" href={`/writing?lesson=${encodeURIComponent(lesson.id)}&question=${encodeURIComponent(task.id)}`}>
                  {copy.writingLink}
                </ButtonLink>
              </Card>
            ))}
          </Section>
        )}
        {lesson.unavailable.length > 0 && (
          <Section title={m.lesson.unavailableTitle}>
            <p className="leading-relaxed text-ink-muted">{f(m.lesson.unavailableIntro, { n: lesson.unavailable.length })}</p>
            <ul className="flex flex-col gap-2">
              {lesson.unavailable.map((a) => (
                <li key={a.id} className="flex items-start gap-3 rounded-control border border-dashed border-line bg-surface-sunken px-4 py-3">
                  <Ban className="mt-0.5 size-5 shrink-0 text-ink-subtle" aria-hidden />
                  <span>
                    <span className="font-bold">{m.lesson.activityTypes[a.type]}</span>
                    <span className="block text-sm text-ink-muted">{m.lesson.unavailableReason[a.reason]}</span>
                  </span>
                </li>
              ))}
            </ul>
          </Section>
        )}
        {speakLine && <MicPractice sentence={speakLine} />}
      </main>
      <footer className="fixed inset-x-0 bottom-0 border-t border-line bg-canvas/95 px-4 pt-4 pb-[max(1rem,env(safe-area-inset-bottom))] backdrop-blur">
        <div className="mx-auto flex max-w-2xl justify-end">
          <Button size="lg" className="w-full sm:w-auto sm:min-w-56" onClick={onStart} loading={starting} autoFocus>
            {answered > 0 ? m.lesson.resumePractice : m.lesson.startPractice}
          </Button>
        </div>
      </footer>
    </div>
  );
}
