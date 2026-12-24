"use client";
import { useRef, useState } from "react";
import { Alert, Button, Card, ErrorState, Field, Input, PageLoading, Textarea, Switch } from "@/components/ui";
import { useApi } from "@/providers/api";
import { useSession } from "@/providers/session";
import { useI18n } from "@/i18n/provider";
import { useQuery } from "@/lib/hooks/use-query";
import { newOperationId, type NewLessonDraft } from "@/lib/api";

type Exercise = {
  strict: boolean;
  kind: "fill" | "mc" | "order" | "write";
  tr: string;
  ru: string;
  answers: string;
  whyTr: string;
  whyRu: string;
  options: string;
};
const emptyQuestion = (): Exercise => ({ strict: false, kind: "fill", tr: "", ru: "", answers: "", whyTr: "", whyRu: "", options: "" });
type Example = { en: string; tr: string; ru: string };
type Word = { word: string; tr: string; ru: string; example: string };
function Control({
  label,
  value,
  onChange,
  long = false,
  min = 1,
}: {
  label: string;
  value: string;
  onChange: (v: string) => void;
  long?: boolean;
  min?: number;
}) {
  return (
    <Field label={label}>
      {(p) =>
        long ? (
          <Textarea id={p.id} value={value} onChange={(e) => onChange(e.target.value)} required minLength={min} />
        ) : (
          <Input id={p.id} value={value} onChange={(e) => onChange(e.target.value)} required minLength={min} />
        )
      }
    </Field>
  );
}
function DraftCard({ draft, onDone }: { draft: NewLessonDraft; onDone: () => void }) {
  const api = useApi();
  const { user } = useSession();
  const { m } = useI18n();
  const t = m.writing;
  const [note, setNote] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<unknown>(null);
  const payload = draft.payload;
  const materials = [payload.material, payload.ru_material].filter((value) => !!value && typeof value === "object") as Record<string, unknown>[];
  const questions = Array.isArray(payload.questions) ? (payload.questions as Record<string, unknown>[]) : [];
  const publish = async () => {
    setBusy(true);
    setError(null);
    try {
      await api.publishNewLesson(draft.draft_id, note);
      onDone();
    } catch (e) {
      setError(e);
    } finally {
      setBusy(false);
    }
  };
  return (
    <Card data-testid={`new-draft-${draft.draft_id}`} className="flex flex-col gap-4">
      <h3 className="text-lg font-bold">{String(payload.title ?? draft.lesson_id)}</h3>
      <p className="text-sm text-ink-muted">{draft.lesson_id}</p>
      <p>{draft.reason}</p>
      <details className="rounded-control border border-line p-3">
        <summary className="cursor-pointer font-bold">{t.adminContent}</summary>
        <div className="mt-4 flex flex-col gap-5">
          {materials.map((material, index) => (
            <section key={index} lang={index ? "ru" : "tr"} className="flex flex-col gap-3">
              <h4 className="font-bold">{String(material.title ?? "")}</h4>
              <p className="whitespace-pre-wrap">{String(material.rule ?? "")}</p>
              <p className="whitespace-pre-wrap" lang="en">
                {String(material.text ?? "")}
              </p>
              {Array.isArray(material.ex) &&
                material.ex.map((example, i) => (
                  <p key={i}>
                    <span lang="en">{String(example.en ?? "")}</span> — {String(example.tr ?? "")}
                  </p>
                ))}
              {Array.isArray(material.real) &&
                material.real.map((line, i) => (
                  <p key={i} lang="en">
                    {String(line)}
                  </p>
                ))}
              {Array.isArray(material.vocab) &&
                material.vocab.map((word, i) => (
                  <p key={i}>
                    <strong lang="en">{String(word.word ?? "")}</strong> — {String(word.meaning ?? "")} <span lang="en">{String(word.example ?? "")}</span>
                  </p>
                ))}
              {Array.isArray(material.sources) &&
                material.sources.map((source, i) =>
                  String(source.url).startsWith("https://") ? (
                    <a
                      key={i}
                      href={String(source.url)}
                      target="_blank"
                      rel="noopener noreferrer"
                      className="font-semibold text-brand-strong underline dark:text-brand-ink"
                    >
                      {String(source.publisher)} — {String(source.title)}
                    </a>
                  ) : null,
                )}
            </section>
          ))}
        </div>
      </details>
      <details className="rounded-control border border-line p-3">
        <summary className="cursor-pointer font-bold">
          {t.questions} · {questions.length}
        </summary>
        <div className="mt-3 flex flex-col gap-3">
          {questions.map((q, i) => (
            <div key={i} className="border-t border-line pt-3">
              <p className="whitespace-pre-wrap">{String(q.prompt ?? "")}</p>
              <p lang="ru">{String((q.ru as Record<string, unknown> | undefined)?.prompt ?? "")}</p>
              <p className="font-semibold" lang="en">
                {Array.isArray(q.answers) ? q.answers.join(" / ") : ""}
              </p>
              <p>{String(q.explanation ?? "")}</p>
            </div>
          ))}
        </div>
      </details>
      {draft.published ? (
        <Alert tone="success">{t.published}</Alert>
      ) : user?.roles.includes("admin") ? (
        <>
          <Control label={t.reviewNote} value={note} onChange={setNote} long min={0} />
          {error != null && <ErrorState error={error} onRetry={publish} />}
          <Button onClick={publish} loading={busy}>
            {t.publish}
          </Button>
        </>
      ) : (
        <Alert tone="info">{t.selfPublish}</Alert>
      )}
    </Card>
  );
}
export function NewLessonsPanel() {
  const [generation, setGeneration] = useState(0);
  return <NewLessonsForm key={generation} onNew={() => setGeneration((n) => n + 1)} />;
}
function NewLessonsForm({ onNew }: { onNew: () => void }) {
  const api = useApi();
  const { m } = useI18n();
  const t = m.writing;
  const drafts = useQuery(() => api.newLessonDrafts(), [api]);
  const [level, setLevel] = useState("L0");
  const [meta, setMeta] = useState({
    titleTr: "",
    titleRu: "",
    ruleTr: "",
    ruleRu: "",
    outcomeTr: "",
    outcomeRu: "",
    reading: "",
    dialogue: "",
    sourceUrl: "",
    sourceTitle: "",
    publisher: "",
    reason: "",
  });
  const [examples, setExamples] = useState<Example[]>(Array.from({ length: 3 }, () => ({ en: "", tr: "", ru: "" })));
  const [words, setWords] = useState<Word[]>(Array.from({ length: 4 }, () => ({ word: "", tr: "", ru: "", example: "" })));
  const [questions, setQuestions] = useState<Exercise[]>(Array.from({ length: 5 }, emptyQuestion));
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<unknown>(null);
  const [saved, setSaved] = useState<string | null>(null);
  const operation = useRef({ signature: "", id: "", lessonId: "custom-" + newOperationId() });
  const set = (k: keyof typeof meta) => (value: string) => {
    setMeta((old) => ({ ...old, [k]: value }));
    setSaved(null);
  };
  const create = async (e?: React.FormEvent) => {
    e?.preventDefault();
    setBusy(true);
    setError(null);
    setSaved(null);
    const id = operation.current.lessonId;
    const source = {
      id: "editor-reference",
      title: meta.sourceTitle,
      publisher: meta.publisher,
      url: meta.sourceUrl,
      use: t.sourceUse,
    };
    const material = (lang: "tr" | "ru") => ({
      title: lang === "tr" ? meta.titleTr : meta.titleRu,
      rule: lang === "tr" ? meta.ruleTr : meta.ruleRu,
      recall: lang === "tr" ? meta.outcomeTr : meta.outcomeRu,
      kind: "real",
      text: meta.reading,
      real: meta.dialogue.split("\n").filter((x) => x.trim()),
      ex: examples.map((x) => ({ en: x.en, tr: x[lang] })),
      vocab: words.map((x) => ({ word: x.word, meaning: x[lang], example: x.example })),
      sources: [source],
      form: "",
      tip: "",
    });
    const body = {
      id,
      legacy_id: 0,
      level,
      title: meta.titleTr,
      recall: meta.outcomeTr,
      explanation: meta.ruleTr,
      content_version: "assigned-by-server",
      translation_status: "unreviewed",
      material: material("tr"),
      ru_material: material("ru"),
      questions: questions.map((q, index) => ({
        id: `${id}-${index}`,
        type: q.kind,
        prompt: q.tr,
        answers: q.answers.split("\n").filter((x) => x.trim()),
        explanation: q.whyTr,
        options: q.kind === "mc" ? q.options.split("\n").filter((x) => x.trim()) : [],
        words: q.kind === "order" ? q.answers.trim().split(/\s+/) : [],
        strict_spelling: q.strict,
        availability: q.kind === "write" ? "requires_review" : "ready",
        ru: { prompt: q.ru, explanation: q.whyRu },
      })),
    };
    const signature = JSON.stringify([body, meta.reason]);
    if (operation.current.signature !== signature) operation.current = { ...operation.current, signature, id: newOperationId() };
    try {
      const draft = await api.createNewLesson({ operation_id: operation.current.id, payload: body, reason: meta.reason });
      setSaved(draft.draft_id);
      drafts.reload();
    } catch (err) {
      setError(err);
    } finally {
      setBusy(false);
    }
  };
  const minWords = ({ L0: 35, L1: 50, L2: 65, L3: 85, L4: 100, L5: 110 } as Record<string, number>)[level] ?? 35;
  return (
    <div className="flex flex-col gap-6">
      <Alert tone="info">{t.draftPolicy}</Alert>
      <details className="rounded-card border border-line p-4">
        <summary className="cursor-pointer text-lg font-bold">{t.newTitle}</summary>
        <form onSubmit={create} className="mt-5 flex flex-col gap-5">
          <Field label={t.level}>
            {(p) => (
              <select id={p.id} value={level} onChange={(e) => setLevel(e.target.value)} className="h-12 rounded-control border-2 border-line bg-surface px-3">
                {["A1", "A2", "B1", "B2", "C1"].map((x, i) => (
                  <option key={x} value={`L${i}`}>
                    {x}
                  </option>
                ))}
              </select>
            )}
          </Field>
          {(["titleTr", "titleRu", "outcomeTr", "outcomeRu", "ruleTr", "ruleRu"] as const).map((k) => (
            <Control key={k} label={t[k]} value={meta[k]} onChange={set(k)} long={k.startsWith("rule")} min={k.startsWith("rule") ? 40 : 1} />
          ))}
          <Control label={`${t.reading} · ${minWords}+ ${t.words}`} value={meta.reading} onChange={set("reading")} long />
          <Control label={t.dialogueLines} value={meta.dialogue} onChange={set("dialogue")} long />
          <h3 className="font-bold">{t.examples}</h3>
          {examples.map((example, i) => (
            <Card key={i} className="grid gap-3 sm:grid-cols-3">
              {(["en", "tr", "ru"] as const).map((lang) => (
                <Control
                  key={lang}
                  label={`${i + 1} · ${lang.toUpperCase()}`}
                  value={example[lang]}
                  onChange={(value) => setExamples((old) => old.map((x, n) => (n === i ? { ...x, [lang]: value } : x)))}
                />
              ))}
            </Card>
          ))}
          <h3 className="font-bold">{t.vocabInContext}</h3>
          {words.map((word, i) => (
            <Card key={i} className="grid gap-3 sm:grid-cols-2">
              {(["word", "tr", "ru", "example"] as const).map((k) => (
                <Control
                  key={k}
                  label={`${i + 1} · ${k === "word" ? "English" : k === "example" ? t.exampleLabel : k.toUpperCase()}`}
                  value={word[k]}
                  onChange={(value) => setWords((old) => old.map((x, n) => (n === i ? { ...x, [k]: value } : x)))}
                />
              ))}
            </Card>
          ))}
          <h3 className="font-bold">{t.questions}</h3>
          <p className="text-sm text-ink-muted">{t.minimum}</p>
          {questions.map((q, i) => (
            <Card key={i} className="flex flex-col gap-3">
              <h4 className="font-bold">
                {t.questions} {i + 1}
              </h4>
              <Switch
                checked={q.strict}
                onChange={(value) => setQuestions((old) => old.map((item, n) => (n === i ? { ...item, strict: value } : item)))}
                label={t.strict}
                description={t.strictHint}
              />
              <Field label={t.questionType}>
                {(p) => (
                  <select
                    id={p.id}
                    value={q.kind}
                    className="h-12 rounded-control border-2 border-line bg-surface px-3"
                    onChange={(e) => setQuestions((old) => old.map((x, n) => (n === i ? { ...x, kind: e.target.value as Exercise["kind"] } : x)))}
                  >
                    <option value="fill">{t.typeFill}</option>
                    <option value="mc">{t.typeMc}</option>
                    <option value="order">{t.typeOrder}</option>
                    <option value="write">{t.typeWrite}</option>
                  </select>
                )}
              </Field>
              {(["tr", "ru", "answers", "whyTr", "whyRu", ...(q.kind === "mc" ? (["options"] as const) : [])] as const).map((k) => (
                <Control
                  key={k}
                  label={
                    k === "tr" ? t.promptTr : k === "ru" ? t.promptRu : k === "answers" ? t.key : k === "whyTr" ? t.whyTr : k === "whyRu" ? t.whyRu : t.options
                  }
                  value={q[k]}
                  onChange={(value) => setQuestions((old) => old.map((x, n) => (n === i ? { ...x, [k]: value } : x)))}
                  long
                />
              ))}{" "}
            </Card>
          ))}
          <Button type="button" variant="secondary" onClick={() => setQuestions((old) => [...old, emptyQuestion()])} disabled={questions.length >= 100}>
            {t.addQuestion}
          </Button>
          <Control label={t.publisher} value={meta.publisher} onChange={set("publisher")} />
          <Control label={t.sourceTitle} value={meta.sourceTitle} onChange={set("sourceTitle")} />
          <Control label={t.sourceUrl} value={meta.sourceUrl} onChange={set("sourceUrl")} />
          <Control label={t.reason} value={meta.reason} onChange={set("reason")} long min={0} />
          {error != null && <ErrorState error={error} onRetry={() => void create()} />}
          <Button type="submit" loading={busy} disabled={!!saved || meta.reading.trim().split(/\s+/).length < minWords}>
            {t.saveDraft}
          </Button>
          {saved && (
            <Button type="button" variant="secondary" onClick={onNew}>
              {t.another}
            </Button>
          )}
          {saved && (
            <Alert tone="success">
              {t.draftSaved} <span className="font-mono">{saved}</span>
            </Alert>
          )}
        </form>
      </details>
      <h2 className="text-xl font-bold">{t.drafts}</h2>
      <Button variant="secondary" onClick={drafts.reload}>
        {t.refresh}
      </Button>
      {drafts.error ? (
        <ErrorState error={drafts.error} onRetry={drafts.reload} />
      ) : drafts.loading ? (
        <PageLoading />
      ) : (
        drafts.data?.map((d) => <DraftCard key={d.draft_id} draft={d} onDone={drafts.reload} />)
      )}
    </div>
  );
}
