import { Fragment } from "react";

/** Renders a question prompt, turning "___" gaps into visible blanks for sighted users. */
export function PromptText({ text, className }: { text: string; className?: string }) {
  const parts = text.split(/(_{2,})/);
  return (
    <p className={className}>
      {parts.map((p, i) =>
        /^_{2,}$/.test(p) ? (
          <span key={i} className="mx-1 inline-block min-w-14 border-b-[3px] border-ink-subtle align-baseline" aria-label="___">
            &nbsp;
          </span>
        ) : (
          <Fragment key={i}>{p}</Fragment>
        ),
      )}
    </p>
  );
}
