"use client";

import { AlertTriangle, ArrowRight } from "lucide-react";
import { Dialog } from "@/components/ui";
import { useI18n } from "@/i18n/provider";
import type { LessonExplanation } from "@/lib/api";

/** Whether an explanation has enough of a rule to be worth reopening during practice. */
export function hasRule(x: LessonExplanation | undefined): x is LessonExplanation {
  return !!x && !!(x.rule || x.body || x.form.length || x.mistakes.length);
}

/** Compact reminder of the lesson's rule, reachable from every question without leaving the session. */
export function RuleSheet({ explanation: x, open, onClose }: { explanation: LessonExplanation; open: boolean; onClose: () => void }) {
  const { m } = useI18n();
  return (
    <Dialog open={open} onClose={onClose} title={m.lesson.rule} closeLabel={m.common.close} className="max-h-[85dvh] max-w-lg overflow-y-auto">
      <div className="flex flex-col gap-4 leading-relaxed">
        {(x.rule || x.body) && <p>{x.rule || x.body}</p>}
        {x.form.length > 0 && (
          <div className="flex flex-col gap-1 rounded-card bg-surface-sunken p-4 font-semibold" lang="en">
            {x.form.map((line, i) => (
              <p key={i} className="break-words">
                {line}
              </p>
            ))}
          </div>
        )}
        {x.examples.length > 0 && (
          <ul className="flex flex-col gap-1">
            {x.examples.slice(0, 3).map((e, i) => (
              <li key={i}>
                <span lang="en" className="font-semibold">
                  {e.en}
                </span>{" "}
                <span className="text-ink-muted">— {e.translation}</span>
              </li>
            ))}
          </ul>
        )}
        {x.mistakes.length > 0 && (
          <section className="flex flex-col gap-2">
            <h3 className="text-sm font-black tracking-wide text-ink-subtle uppercase">{m.lesson.mistakes}</h3>
            {x.mistakes.map((mk, i) => (
              <div key={i} className="rounded-control border border-line px-3 py-2">
                <p className="flex items-start gap-2" lang="en">
                  <AlertTriangle className="mt-1 size-4 shrink-0 text-danger" aria-hidden />
                  <span className="text-danger-ink line-through decoration-danger/50 dark:text-danger">{mk.wrong}</span>
                </p>
                <p className="flex items-start gap-2 font-semibold" lang="en">
                  <ArrowRight className="mt-1 size-4 shrink-0 text-success" aria-hidden />
                  {mk.right}
                </p>
                {mk.why && <p className="mt-1 text-sm text-ink-muted">{mk.why}</p>}
              </div>
            ))}
          </section>
        )}
      </div>
    </Dialog>
  );
}
