"use client";

import { BookOpen, Headphones, X } from "lucide-react";
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { AudioControls } from "@/components/media/audio-controls";
import { Alert, Button, Dialog, errorMessage, ProgressBar } from "@/components/ui";
import { useI18n } from "@/i18n/provider";
import { newOperationId, type Assessment, type LessonExplanation, type LessonResult, type LessonSession, type Locale, type Question } from "@/lib/api";
import { isApiError } from "@/lib/api/errors";
import { pendingAnswer, pendingCompletion } from "@/lib/pending";
import { playCue } from "@/lib/sound";
import { useApi } from "@/providers/api";
import { useSession } from "@/providers/session";
import { ChoiceQuestion } from "./choice-question";
import { ClozeQuestion } from "./cloze-question";
import { FeedbackPanel } from "./feedback-panel";
import { MatchQuestion } from "./match-question";
import { OrderQuestion } from "./order-question";
import { PromptText } from "./prompt-text";
import { ReportDialog } from "./report-dialog";
import { SpeakingAnswer } from "./speaking-answer";
import { hasRule, RuleSheet } from "./rule-sheet";
import { TextAnswer } from "./text-answer";

// Prompts of these types are English sentences; others mix in explanation-language hints.
const englishPrompt = new Set(["meaning", "fix", "listen_gap"]);

type Props = {
  session: LessonSession;
  contentLocale: Locale;
  onFinished: (result: LessonResult) => void;
  onExit: () => void;
  /** The lesson's rule, reopenable from any question; absent for mixed review/practice sessions. */
  rule?: LessonExplanation;
};

/**
 * Runs a lesson/review/placement session against the backend. The backend decides
 * correctness; this component only collects answers, shows the returned assessment,
 * and keeps typed text plus operation ids so retries are safe after connection loss.
 */
export function LessonPlayer({ session, contentLocale, onFinished, onExit, rule }: Props) {
  const { m, f } = useI18n();
  const api = useApi();
  const { user } = useSession();
  const prefs = user?.preferences;
  const sound = prefs?.soundEffects ?? false;
  // Daily practice can grow: a mistake inserts a follow-up question a few items later.
  const [questions, setQuestions] = useState(session.questions);
  const total = questions.length;

  const [answers, setAnswers] = useState<Record<string, Assessment>>(() => Object.fromEntries(session.answers.map((a) => [a.questionId, a])));
  const answeredBefore = useMemo(() => new Set([...session.answeredQuestionIds, ...session.answers.map((a) => a.questionId)]), [session]);
  const firstOpen = session.questions.findIndex((q) => !answeredBefore.has(q.id));
  const [index, setIndex] = useState(firstOpen === -1 ? total - 1 : firstOpen);
  const q: Question | undefined = questions[index];
  const restored = useMemo(() => {
    const p = pendingAnswer.get(session.id);
    return p && p.questionId === q?.id ? p : null;
    // Only consulted when a question first appears.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [session.id, index]);
  const [value, setValue] = useState(restored?.answer ?? "");
  const operations = useRef<Record<string, string>>({});
  const pendingSkips = useRef<Record<string, "cannot_listen" | undefined>>({});
  const [submitting, setSubmitting] = useState(false);
  const [error, setError] = useState<unknown>(null);
  const [finishing, setFinishing] = useState(firstOpen === -1);
  const [exitOpen, setExitOpen] = useState(false);
  const [reportOpen, setReportOpen] = useState(false);
  const [ruleOpen, setRuleOpen] = useState(false);
  const assessment = q ? (answers[q.id] ?? null) : null;
  // Thinking time per question; unknown for an answer restored after a reload.
  const shownAt = useRef(0);
  useEffect(() => {
    shownAt.current = performance.now();
  }, [q?.id]);
  const answeredCount = new Set([...answeredBefore, ...Object.keys(answers)]).size;
  const hasDraft = !assessment && value.trim().length > 0;

  const opFor = useCallback(
    (qid: string) => {
      if (restored?.questionId === qid) operations.current[qid] ??= restored.operationId;
      return (operations.current[qid] ??= newOperationId());
    },
    [restored],
  );

  const finish = useCallback(async () => {
    setFinishing(true);
    setError(null);
    const operationId = pendingCompletion.get(session.id) ?? newOperationId();
    pendingCompletion.set(session.id, operationId);
    try {
      const result = await api.completeSession(session.id, { operationId, mode: session.mode });
      // Backends that do not list mistakes get them from the assessments seen in this visit.
      if (result.mistakes.length === 0)
        result.mistakes = Object.values(answers)
          .filter((a) => a.verdict === "incorrect")
          .map((a) => ({
            questionId: a.questionId,
            prompt: questions.find((x) => x.id === a.questionId)?.prompt ?? "",
            submitted: a.submitted,
            canonical: a.canonical,
            explanation: a.explanation,
          }));
      pendingCompletion.set(session.id, null);
      if (sound) playCue("complete");
      onFinished(result);
    } catch (e) {
      setError(e);
    }
  }, [answers, api, onFinished, questions, sound, session.id, session.mode]);

  // A session reopened with every question answered goes straight to completion.
  const autoFinished = useRef(false);
  useEffect(() => {
    if (firstOpen === -1 && !autoFinished.current) {
      autoFinished.current = true;
      void finish();
    }
  }, [firstOpen, finish]);

  const submit = useCallback(
    async (requestedSkip?: "cannot_listen") => {
      if (!q || assessment || submitting) return;
      const skip = requestedSkip ?? pendingSkips.current[q.id] ?? restored?.skip;
      if (!skip && !value.trim()) return;
      const operationId = opFor(q.id);
      const answer = skip ? "" : value;
      const responseMs = skip || restored?.questionId === q.id ? undefined : Math.round(performance.now() - shownAt.current);
      pendingSkips.current[q.id] = skip;
      pendingAnswer.set(session.id, { questionId: q.id, answer, operationId, skip });
      setSubmitting(true);
      setError(null);
      try {
        const a = await api.submitAnswer(session.id, { questionId: q.id, answer, operationId, skip, mode: session.mode, responseMs });
        pendingAnswer.set(session.id, null);
        delete pendingSkips.current[q.id];
        setAnswers((prev) => ({ ...prev, [q.id]: a }));
        if (a.followUpQuestionId)
          void api
            .session(session.id)
            .then((s) => setQuestions(s.questions))
            .catch(() => undefined);
        if (sound && a.verdict !== "self_review" && a.verdict !== "skipped") playCue(a.verdict === "incorrect" ? "incorrect" : "correct");
      } catch (e) {
        setError(e);
      } finally {
        setSubmitting(false);
      }
    },
    [api, assessment, opFor, sound, q, restored, session.id, session.mode, submitting, value],
  );

  const next = useCallback(() => {
    if (index < total - 1) {
      setIndex((i) => i + 1);
      setValue("");
      setError(null);
    } else void finish();
  }, [finish, index, total]);

  // Enter checks the answer (or continues); Ctrl/Cmd+Enter inside multi-line writing.
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key !== "Enter" || exitOpen || reportOpen || ruleOpen || finishing) return;
      const t = e.target as HTMLElement | null;
      if (t?.tagName === "BUTTON" || t?.tagName === "A") return;
      if (t?.tagName === "TEXTAREA" && !(e.metaKey || e.ctrlKey)) return;
      e.preventDefault();
      if (assessment) next();
      else void submit();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [assessment, exitOpen, finishing, next, reportOpen, ruleOpen, submit]);

  // Guard against losing a typed-but-unchecked answer on tab close.
  useEffect(() => {
    if (!hasDraft) return;
    const onBefore = (e: BeforeUnloadEvent) => e.preventDefault();
    window.addEventListener("beforeunload", onBefore);
    return () => window.removeEventListener("beforeunload", onBefore);
  }, [hasDraft]);

  const requestExit = () => (answeredCount > 0 || hasDraft ? setExitOpen(true) : onExit());
  const progressValue = answeredCount;

  if (!q) return null;
  const choice = q.type === "mc" || q.type === "meaning" || q.type === "listen_choose";
  // These answer types have their own controls; everything else is typed.
  const built = choice || ["order", "anagram", "match", "cloze", "speak"].includes(q.type);
  const locked = !!assessment || submitting;
  // A word-bank passage is shown inside its own control, not as the heading.
  const heading = q.type === "cloze" ? "" : q.prompt;
  const instruction = m.lesson.instructions[q.type];
  const networkish = isApiError(error) && error.retryable;

  return (
    <div className="flex min-h-dvh flex-col">
      <header className="sticky top-0 z-20 bg-canvas/95 backdrop-blur">
        <div className="mx-auto flex max-w-2xl items-center gap-3 px-4 py-3">
          <Button variant="ghost" size="icon" onClick={requestExit} aria-label={m.lesson.exit}>
            <X className="size-6" aria-hidden />
          </Button>
          <ProgressBar value={progressValue} max={total} label={f(m.lesson.progressLabel, { n: progressValue, total })} className="h-4 flex-1" />
          <span className="min-w-12 text-right text-sm font-bold text-ink-muted tabular-nums" aria-hidden>
            {Math.min(index + 1, total)}/{total}
          </span>
          {hasRule(rule) && (
            <Button variant="ghost" size="icon" onClick={() => setRuleOpen(true)} aria-label={m.lesson.showRule} title={m.lesson.showRule}>
              <BookOpen className="size-6" aria-hidden />
            </Button>
          )}
        </div>
      </header>

      <main id="main" className="flex-1">
        <form
          key={q.id}
          onSubmit={(e) => {
            e.preventDefault();
            if (assessment) next();
            else void submit();
          }}
          className="mx-auto flex max-w-2xl animate-rise flex-col gap-6 px-4 pt-4 pb-8"
          aria-labelledby={`q-${q.id}`}
        >
          {q.readingContext && (
            <section className="rounded-card border border-line bg-surface p-4" aria-label={m.lesson.reading}>
              <h2 className="mb-3 text-sm font-bold text-ink-muted">{m.lesson.reading}</h2>
              <p className="whitespace-pre-wrap leading-relaxed" lang="en">
                {q.readingContext}
              </p>
            </section>
          )}
          <div className="flex flex-col gap-2">
            {q.focus && (
              <p className="text-sm font-bold text-brand-ink">
                {m.learning.focus[q.focus.kind]}
                {q.focus.title ? ` · ${q.focus.title}` : ""}
              </p>
            )}
            <p className="text-sm font-bold tracking-wide text-ink-subtle uppercase">{instruction}</p>
            {heading && (
              <h1
                id={`q-${q.id}`}
                lang={englishPrompt.has(q.type) ? "en" : contentLocale}
                className="text-2xl leading-snug font-extrabold break-words text-balance sm:text-3xl"
              >
                <PromptText text={heading} className="inline" />
              </h1>
            )}
            {!heading && (
              <h1 id={`q-${q.id}`} className="sr-only">
                {instruction}
              </h1>
            )}
          </div>

          {q.audio && (
            <div className="flex flex-col items-center gap-3 rounded-card border border-line bg-surface p-5">
              <AudioControls audio={q.audio} variant={prefs?.englishVariant ?? "us"} slowDefault={prefs?.slowAudio} autoPlay={!assessment} />
              {!assessment && api.capabilities.skipListening && q.canSkipListening !== false && (
                <Button variant="ghost" size="sm" onClick={() => void submit("cannot_listen")} disabled={submitting}>
                  <Headphones className="size-4" aria-hidden /> {m.audio.cantListen}
                </Button>
              )}
            </div>
          )}

          {choice && q.options && (
            <ChoiceQuestion
              options={q.options}
              value={value}
              onChange={setValue}
              assessment={assessment}
              label={instruction}
              lang={q.type === "meaning" || q.type === "listen_choose" ? contentLocale : "en"}
            />
          )}
          {q.type === "order" && q.tokens && <OrderQuestion tokens={q.tokens} onChange={setValue} locked={locked} />}
          {q.type === "anagram" && q.tokens && <OrderQuestion tokens={q.tokens} onChange={setValue} locked={locked} letters />}
          {q.type === "match" && q.tokens && q.options && (
            <MatchQuestion words={q.tokens} options={q.options} onChange={setValue} locked={locked} results={assessment?.itemResults} />
          )}
          {q.type === "cloze" && q.options && (
            <ClozeQuestion text={q.prompt} bank={q.options} onChange={setValue} locked={locked} results={assessment?.itemResults} />
          )}
          {q.type === "speak" && <SpeakingAnswer value={value} onChange={setValue} locked={locked} />}
          {!built && <TextAnswer value={value} onChange={setValue} multiline={q.type === "write"} locked={locked} label={m.lesson.answerLabel} autoFocus />}

          {error != null && !finishing && (
            <Alert
              tone={networkish ? "warning" : "danger"}
              live
              action={
                networkish ? (
                  <Button size="sm" variant="secondary" onClick={() => void submit()}>
                    {m.common.retry}
                  </Button>
                ) : undefined
              }
            >
              {networkish ? m.lesson.pendingRetry : errorMessage(error, m)}
            </Alert>
          )}
        </form>
      </main>

      <footer className="sticky bottom-0 z-20">
        {assessment ? (
          <FeedbackPanel
            assessment={assessment}
            onContinue={next}
            onReport={api.capabilities.reports && session.lessonId && session.contentVersion ? () => setReportOpen(true) : undefined}
            continueLabel={index < total - 1 ? m.lesson.next : m.lesson.finish}
            speak={q.focus?.kind === "vocabulary" && !assessment.itemResults ? (assessment.canonical ?? undefined) : undefined}
          />
        ) : finishing ? (
          <div className="border-t border-line bg-surface px-4 py-4">
            <div className="mx-auto flex max-w-2xl flex-col gap-3">
              {error != null ? (
                <Alert
                  tone="warning"
                  live
                  action={
                    <Button size="sm" variant="secondary" onClick={() => void finish()}>
                      {m.common.retry}
                    </Button>
                  }
                >
                  {errorMessage(error, m)}
                </Alert>
              ) : (
                <p role="status" className="text-center font-semibold text-ink-muted">
                  {m.results.finishing}
                </p>
              )}
            </div>
          </div>
        ) : (
          <div className="border-t border-line bg-canvas/95 px-4 pt-4 pb-[max(1rem,env(safe-area-inset-bottom))] backdrop-blur">
            <div className="mx-auto flex max-w-2xl items-center justify-end gap-3">
              <Button size="lg" className="w-full sm:w-auto sm:min-w-44" onClick={() => void submit()} disabled={!value.trim()} loading={submitting}>
                {submitting ? m.lesson.checking : m.lesson.check}
              </Button>
            </div>
          </div>
        )}
      </footer>

      <Dialog
        open={exitOpen}
        onClose={() => setExitOpen(false)}
        title={m.lesson.exitTitle}
        description={f(m.lesson.exitBody, { n: answeredCount })}
        closeLabel={m.common.close}
        footer={
          <>
            <Button variant="secondary" onClick={onExit}>
              {m.lesson.exitConfirm}
            </Button>
            <Button onClick={() => setExitOpen(false)}>{m.lesson.exitStay}</Button>
          </>
        }
      />
      {hasRule(rule) && <RuleSheet explanation={rule} open={ruleOpen} onClose={() => setRuleOpen(false)} />}
      <ReportDialog
        open={reportOpen}
        onClose={() => setReportOpen(false)}
        questionId={q.id}
        lessonId={session.lessonId}
        contentVersion={session.contentVersion}
        submitted={assessment?.submitted ?? (value || null)}
      />
    </div>
  );
}
