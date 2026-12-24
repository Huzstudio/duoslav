"use client";

import { useEffect, useRef } from "react";
import { Input, Textarea } from "@/components/ui";
import { useI18n } from "@/i18n/provider";

/**
 * English answer field. Autocorrect/capitalisation are off so mobile keyboards do not
 * rewrite the learner's answer; apostrophes (straight or typographic) are kept as typed.
 */
export function TextAnswer({
  value,
  onChange,
  multiline,
  locked,
  label,
  autoFocus,
}: {
  value: string;
  onChange: (v: string) => void;
  multiline?: boolean;
  locked: boolean;
  label: string;
  autoFocus?: boolean;
}) {
  const { m } = useI18n();
  const ref = useRef<HTMLInputElement & HTMLTextAreaElement>(null);
  useEffect(() => {
    if (autoFocus && !locked) ref.current?.focus({ preventScroll: true });
  }, [autoFocus, locked]);
  const common = {
    ref,
    lang: "en",
    value,
    readOnly: locked,
    "aria-label": label,
    autoComplete: "off",
    autoCorrect: "off",
    autoCapitalize: "off",
    spellCheck: false,
    enterKeyHint: "done" as const,
    onChange: (e: React.ChangeEvent<HTMLInputElement | HTMLTextAreaElement>) => onChange(e.target.value),
  };
  return multiline ? (
    <Textarea {...common} rows={5} maxLength={2000} placeholder={m.lesson.writePlaceholder} className="text-lg" />
  ) : (
    <Input {...common} maxLength={500} placeholder={m.lesson.answerPlaceholder} className="h-14 text-lg" />
  );
}
