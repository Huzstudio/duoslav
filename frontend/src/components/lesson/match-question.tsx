"use client";

import { Check, X } from "lucide-react";
import { useEffect, useId, useState } from "react";
import { useI18n } from "@/i18n/provider";
import { cn } from "@/lib/cn";

export const selectClass =
  "h-11 min-w-0 rounded-control border-2 border-line bg-surface px-2 font-semibold text-ink focus-visible:border-brand disabled:opacity-100";

/** Per-item result mark shown after assessment. */
export function ItemMark({ ok }: { ok: boolean | undefined }) {
  const { m } = useI18n();
  if (ok === undefined) return null;
  return ok ? (
    <Check className="size-5 shrink-0 text-success" aria-label={m.lesson.verdict.correct} />
  ) : (
    <X className="size-5 shrink-0 text-danger" aria-label={m.lesson.verdict.incorrect} />
  );
}

/**
 * Pair each word with one meaning from a native select (works with screen readers, keyboards
 * and small screens). The value is one chosen meaning per line, empty until every word is paired.
 */
export function MatchQuestion({
  words,
  options,
  onChange,
  locked,
  results,
}: {
  words: string[];
  options: string[];
  onChange: (v: string) => void;
  locked: boolean;
  results?: boolean[] | null;
}) {
  const { m } = useI18n();
  const id = useId();
  const [picked, setPicked] = useState<string[]>(() => words.map(() => ""));
  useEffect(() => {
    onChange(picked.every(Boolean) ? picked.join("\n") : "");
  }, [picked, onChange]);
  return (
    <ul className="flex flex-col gap-3">
      {words.map((w, i) => (
        <li key={i} className="grid grid-cols-[minmax(0,2fr)_minmax(0,3fr)_auto] items-center gap-3">
          <label htmlFor={`${id}-${i}`} lang="en" className="font-bold break-words">
            {w}
          </label>
          <select
            id={`${id}-${i}`}
            className={cn(selectClass, results?.[i] === false && "border-danger")}
            value={picked[i]}
            disabled={locked}
            onChange={(e) => setPicked((p) => p.map((v, j) => (j === i ? e.target.value : v)))}
          >
            <option value="">{m.lesson.choose}</option>
            {options.map((o) => (
              <option key={o} value={o}>
                {o}
              </option>
            ))}
          </select>
          <ItemMark ok={results?.[i]} />
        </li>
      ))}
    </ul>
  );
}
