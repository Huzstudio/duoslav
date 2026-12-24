"use client";

import { FilePenLine, Send } from "lucide-react";
import { useState } from "react";
import { Alert, Badge, Button, Card, errorMessage, Field, Input, Textarea } from "@/components/ui";
import { useI18n } from "@/i18n/provider";
import type { CorrectionDraft, CorrectionSource } from "@/lib/api";
import { isApiError } from "@/lib/api/errors";
import { useApi } from "@/providers/api";

const REASON_MIN = 10;
const REASON_MAX = 2000;

/** Explains backend correction rules by their own codes; falls back to the generic message. */
function useCorrectionError() {
  const { m } = useI18n();
  return (e: unknown) => {
    const detail = isApiError(e) ? e.detail : null;
    const known = detail ? (m.admin.corrections.errors as Record<string, string>)[detail] : undefined;
    return known ?? errorMessage(e, m);
  };
}

function SourceEditor() {
  const { m, f } = useI18n();
  const api = useApi();
  const explain = useCorrectionError();
  const [lessonId, setLessonId] = useState("");
  const [source, setSource] = useState<CorrectionSource | null>(null);
  const [json, setJson] = useState("");
  const [reason, setReason] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [draftId, setDraftId] = useState<string | null>(null);
  const t = m.admin.corrections;

  const open = async (e: React.FormEvent) => {
    e.preventDefault();
    setBusy(true);
    setError(null);
    setDraftId(null);
    try {
      const s = await api.correctionSource(lessonId.trim());
      setSource(s);
      setJson(JSON.stringify(s.payload, null, 2));
      setReason("");
    } catch (err) {
      setSource(null);
      setError(explain(err));
    } finally {
      setBusy(false);
    }
  };

  const submit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!source) return;
    let payload: Record<string, unknown>;
    try {
      payload = JSON.parse(json);
    } catch {
      setError(t.invalidJson);
      return;
    }
    setBusy(true);
    setError(null);
    try {
      const d = await api.createCorrectionDraft(source.lessonId, { baseVersion: source.contentVersion, payload, reason: reason.trim() });
      setDraftId(d.draftId);
    } catch (err) {
      setError(explain(err));
    } finally {
      setBusy(false);
    }
  };

  const reasonLen = reason.trim().length;
  return (
    <Card className="flex flex-col gap-5">
      <h2 className="flex items-center gap-2 text-lg font-extrabold">
        <FilePenLine className="size-5 text-brand" aria-hidden /> {t.sourceTitle}
      </h2>
      <form onSubmit={open} className="flex flex-col gap-3 sm:flex-row sm:items-end">
        <Field label={t.lessonId} className="flex-1">
          {(p) => <Input id={p.id} value={lessonId} onChange={(e) => setLessonId(e.target.value)} inputMode="text" autoComplete="off" />}
        </Field>
        <Button type="submit" variant="secondary" loading={busy && !source} disabled={!lessonId.trim()}>
          {t.open}
        </Button>
      </form>

      {error && (
        <Alert tone="danger" live>
          {error}
        </Alert>
      )}

      {source && (
        <form onSubmit={submit} className="flex flex-col gap-4">
          <div className="flex flex-wrap items-center gap-2">
            <Badge tone="brand">{source.levelId}</Badge>
            <Badge>{f(t.legacy, { id: source.legacyId })}</Badge>
            <Badge>{source.translationStatus}</Badge>
            <span className="font-bold">{source.title}</span>
          </div>
          <p className="text-sm break-all text-ink-muted">{f(t.version, { v: source.contentVersion })}</p>
          <div className="overflow-x-auto rounded-control border border-line">
            <table className="w-full text-left text-sm">
              <caption className="sr-only">{t.questions}</caption>
              <thead className="bg-surface-muted">
                <tr>
                  <th className="px-3 py-2">{t.columns.id}</th>
                  <th className="px-3 py-2">{t.columns.type}</th>
                  <th className="px-3 py-2">{t.columns.availability}</th>
                  <th className="px-3 py-2">{t.columns.answers}</th>
                </tr>
              </thead>
              <tbody>
                {source.questions.map((q) => (
                  <tr key={q.id} className="border-t border-line">
                    <td className="px-3 py-2 font-mono">{q.id}</td>
                    <td className="px-3 py-2">{q.type}</td>
                    <td className="px-3 py-2">{q.availability}</td>
                    <td className="px-3 py-2 tabular-nums">{q.answers}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
          <Field label={t.payload} hint={t.payloadHint}>
            {(p) => (
              <Textarea
                id={p.id}
                aria-describedby={p.describedBy}
                value={json}
                onChange={(e) => setJson(e.target.value)}
                spellCheck={false}
                className="min-h-80 font-mono text-sm"
              />
            )}
          </Field>
          <Field label={t.reason} hint={f(t.reasonHint, { min: REASON_MIN, max: REASON_MAX })}>
            {(p) => <Textarea id={p.id} aria-describedby={p.describedBy} value={reason} onChange={(e) => setReason(e.target.value)} maxLength={REASON_MAX} />}
          </Field>
          <Button type="submit" loading={busy} disabled={reasonLen < REASON_MIN}>
            {t.createDraft}
          </Button>
          {draftId && (
            <Alert tone="success" live>
              {f(t.draftCreated, { id: draftId })}
            </Alert>
          )}
        </form>
      )}
    </Card>
  );
}

function DraftReview() {
  const { m, f } = useI18n();
  const api = useApi();
  const explain = useCorrectionError();
  const [draftId, setDraftId] = useState("");
  const [draft, setDraft] = useState<CorrectionDraft | null>(null);
  const [note, setNote] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [published, setPublished] = useState<string | null>(null);
  const t = m.admin.corrections;

  const open = async (e: React.FormEvent) => {
    e.preventDefault();
    setBusy(true);
    setError(null);
    setPublished(null);
    try {
      setDraft(await api.correctionDraft(draftId.trim()));
    } catch (err) {
      setDraft(null);
      setError(explain(err));
    } finally {
      setBusy(false);
    }
  };

  const publish = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!draft) return;
    setBusy(true);
    setError(null);
    try {
      const p = await api.publishCorrection(draft.draftId, note.trim());
      setPublished(p.contentVersion);
      setDraft(await api.correctionDraft(draft.draftId));
    } catch (err) {
      setError(explain(err));
    } finally {
      setBusy(false);
    }
  };

  return (
    <Card className="flex flex-col gap-5">
      <h2 className="flex items-center gap-2 text-lg font-extrabold">
        <Send className="size-5 text-brand" aria-hidden /> {t.reviewTitle}
      </h2>
      <p className="text-sm text-ink-muted">{t.reviewRule}</p>
      <form onSubmit={open} className="flex flex-col gap-3 sm:flex-row sm:items-end">
        <Field label={t.draftId} className="flex-1">
          {(p) => <Input id={p.id} value={draftId} onChange={(e) => setDraftId(e.target.value)} autoComplete="off" spellCheck={false} />}
        </Field>
        <Button type="submit" variant="secondary" loading={busy && !draft} disabled={!draftId.trim()}>
          {t.open}
        </Button>
      </form>
      {error && (
        <Alert tone="danger" live>
          {error}
        </Alert>
      )}
      {draft && (
        <form onSubmit={publish} className="flex flex-col gap-4">
          <dl className="grid gap-2 text-sm sm:grid-cols-[auto_1fr] sm:gap-x-4">
            <dt className="font-bold">{t.lessonId}</dt>
            <dd className="font-mono">{draft.lessonId}</dd>
            <dt className="font-bold">{t.reason}</dt>
            <dd className="whitespace-pre-wrap">{draft.reason}</dd>
            <dt className="font-bold">{t.questions}</dt>
            <dd className="tabular-nums">{draft.questionCount}</dd>
            <dt className="font-bold">{t.status}</dt>
            <dd>{draft.publishedBy ? t.statusPublished : t.statusPending}</dd>
            {draft.reviewNote && (
              <>
                <dt className="font-bold">{t.reviewNote}</dt>
                <dd className="whitespace-pre-wrap">{draft.reviewNote}</dd>
              </>
            )}
          </dl>
          {!draft.publishedBy && (
            <>
              <Field label={t.reviewNote} hint={f(t.reasonHint, { min: REASON_MIN, max: REASON_MAX })}>
                {(p) => <Textarea id={p.id} aria-describedby={p.describedBy} value={note} onChange={(e) => setNote(e.target.value)} maxLength={REASON_MAX} />}
              </Field>
              <Button type="submit" loading={busy}>
                {t.publish}
              </Button>
            </>
          )}
          {published && (
            <Alert tone="success" live>
              {f(t.published, { v: published })}
            </Alert>
          )}
        </form>
      )}
    </Card>
  );
}

/** Content corrections: an editor drafts, a different administrator reviews and publishes. */
export function CorrectionsPanel() {
  const { m } = useI18n();
  return (
    <div className="flex flex-col gap-6">
      <Alert tone="info">{m.admin.corrections.notExpertApproval}</Alert>
      <SourceEditor />
      <DraftReview />
    </div>
  );
}
