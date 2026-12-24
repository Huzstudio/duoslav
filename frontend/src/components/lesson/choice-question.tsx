"use client";

import { useEffect } from "react";
import { ChoiceCard } from "@/components/ui";
import type { Assessment } from "@/lib/api";

const isTyping = (t: EventTarget | null) => t instanceof HTMLElement && (t.isContentEditable || ["INPUT", "TEXTAREA", "SELECT"].includes(t.tagName));

export function ChoiceQuestion({
  options,
  value,
  onChange,
  assessment,
  label,
  lang,
}: {
  options: string[];
  value: string;
  onChange: (v: string) => void;
  assessment: Assessment | null;
  label: string;
  lang?: string;
}) {
  useEffect(() => {
    if (assessment) return;
    const onKey = (e: KeyboardEvent) => {
      if (isTyping(e.target) || e.metaKey || e.ctrlKey || e.altKey) return;
      const n = Number(e.key);
      if (n >= 1 && n <= options.length) {
        e.preventDefault();
        onChange(options[n - 1]!);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [assessment, onChange, options]);

  const correct = assessment ? new Set(assessment.acceptedAnswers) : null;
  return (
    <div role="radiogroup" aria-label={label} className="grid gap-3">
      {options.map((o, i) => (
        <ChoiceCard
          key={o}
          selected={value === o}
          disabled={!!assessment}
          onSelect={() => onChange(o)}
          hint={<span aria-hidden>{i + 1}</span>}
          state={correct ? (correct.has(o) ? "correct" : value === o ? "incorrect" : null) : null}
        >
          <span lang={lang}>{o}</span>
        </ChoiceCard>
      ))}
    </div>
  );
}
