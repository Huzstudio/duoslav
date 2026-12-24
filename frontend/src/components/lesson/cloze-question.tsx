"use client";

import { Fragment, useEffect, useState } from "react";
import { useI18n } from "@/i18n/provider";
import { cn } from "@/lib/cn";
import { ItemMark, selectClass } from "./match-question";

/**
 * A passage with gaps (`___`) filled from a word bank through inline selects. The value is one
 * word per gap, one per line, empty until every gap is filled.
 */
export function ClozeQuestion({
  text,
  bank,
  onChange,
  locked,
  results,
}: {
  text: string;
  bank: string[];
  onChange: (v: string) => void;
  locked: boolean;
  results?: boolean[] | null;
}) {
  const { m, f } = useI18n();
  const parts = text.split("___");
  const [picked, setPicked] = useState<string[]>(() => parts.slice(1).map(() => ""));
  useEffect(() => {
    onChange(picked.every(Boolean) ? picked.join("\n") : "");
  }, [picked, onChange]);
  return (
    <div className="flex flex-col gap-4">
      <p className="text-sm text-ink-muted">
        {m.lesson.wordBank}: <span lang="en">{bank.join(" · ")}</span>
      </p>
      <p lang="en" className="text-lg leading-[2.6]">
        {parts.map((part, i) => (
          <Fragment key={i}>
            {part}
            {i < parts.length - 1 && (
              <span className="inline-flex items-center gap-1 align-middle">
                <select
                  aria-label={f(m.lesson.gap, { n: i + 1 })}
                  className={cn(selectClass, "h-10 text-base", results?.[i] === false && "border-danger")}
                  value={picked[i]}
                  disabled={locked}
                  onChange={(e) => setPicked((p) => p.map((v, j) => (j === i ? e.target.value : v)))}
                >
                  <option value="">…</option>
                  {bank.map((w) => (
                    <option key={w} value={w}>
                      {w}
                    </option>
                  ))}
                </select>
                <ItemMark ok={results?.[i]} />
              </span>
            )}
          </Fragment>
        ))}
      </p>
    </div>
  );
}
