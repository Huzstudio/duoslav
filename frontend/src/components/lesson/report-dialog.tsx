"use client";

import { useState } from "react";
import { Alert, Button, Dialog, errorMessage, Field, Textarea } from "@/components/ui";
import { useI18n } from "@/i18n/provider";
import type { ReportKind } from "@/lib/api";
import { useApi } from "@/providers/api";

const kinds: ReportKind[] = ["answer_rejected", "content_error", "audio_problem", "other"];

export function ReportDialog({
  open,
  onClose,
  questionId,
  lessonId,
  contentVersion,
  submitted,
}: {
  open: boolean;
  onClose: () => void;
  questionId: string | null;
  lessonId: string | null;
  contentVersion: string | null;
  submitted: string | null;
}) {
  const { m } = useI18n();
  const api = useApi();
  const [kind, setKind] = useState<ReportKind>(submitted ? "answer_rejected" : "content_error");
  const [message, setMessage] = useState("");
  const [state, setState] = useState<"idle" | "sending" | "sent">("idle");
  const [error, setError] = useState<unknown>(null);
  const close = () => {
    onClose();
    if (state === "sent") {
      setState("idle");
      setMessage("");
    }
  };
  return (
    <Dialog
      open={open}
      onClose={close}
      title={m.lesson.reportTitle}
      closeLabel={m.common.close}
      footer={
        state === "sent" ? (
          <Button onClick={close}>{m.common.close}</Button>
        ) : (
          <>
            <Button variant="secondary" onClick={close}>
              {m.common.cancel}
            </Button>
            <Button
              loading={state === "sending"}
              onClick={async () => {
                setState("sending");
                setError(null);
                try {
                  await api.report({ questionId, lessonId, contentVersion, kind, message: message.trim(), submitted });
                  setState("sent");
                } catch (e) {
                  setError(e);
                  setState("idle");
                }
              }}
            >
              {m.common.send}
            </Button>
          </>
        )
      }
    >
      {state === "sent" ? (
        <Alert tone="success" live>
          {m.lesson.reportSent}
        </Alert>
      ) : (
        <div className="flex flex-col gap-4">
          <fieldset className="flex flex-col gap-2">
            {kinds.map((k) => (
              <label
                key={k}
                className="flex min-h-11 cursor-pointer items-center gap-3 rounded-control border-2 border-line px-3 has-[:checked]:border-accent has-[:checked]:bg-accent-soft"
              >
                <input type="radio" name="report-kind" value={k} checked={kind === k} onChange={() => setKind(k)} className="size-4 accent-[var(--accent)]" />
                {m.lesson.reportKinds[k]}
              </label>
            ))}
          </fieldset>
          <Field label={m.lesson.reportMessage}>
            {(p) => <Textarea id={p.id} value={message} maxLength={1000} onChange={(e) => setMessage(e.target.value)} />}
          </Field>
          <p className="text-xs text-ink-subtle">{m.lesson.reportNote}</p>
          {error != null && (
            <Alert tone="danger" live>
              {errorMessage(error, m)}
            </Alert>
          )}
        </div>
      )}
    </Dialog>
  );
}
