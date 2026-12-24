"use client";

import { Eye, EyeOff } from "lucide-react";
import { forwardRef, useId, useState, type InputHTMLAttributes, type ReactNode, type TextareaHTMLAttributes } from "react";
import { cn } from "@/lib/cn";

const control =
  "w-full rounded-control border-2 border-line bg-surface px-4 text-base text-ink placeholder:text-ink-subtle transition-colors focus:border-accent focus:outline-none aria-invalid:border-danger disabled:opacity-60";

type FieldProps = {
  label: ReactNode;
  hint?: ReactNode;
  error?: ReactNode;
  id?: string;
  children: (props: { id: string; describedBy?: string; invalid: boolean }) => ReactNode;
  className?: string;
  labelAction?: ReactNode;
};

/** Label + control + hint/error wiring shared by every form control. */
export function Field({ label, hint, error, id, children, className, labelAction }: FieldProps) {
  const auto = useId();
  const fieldId = id ?? auto;
  const hintId = hint ? `${fieldId}-hint` : undefined;
  const errorId = error ? `${fieldId}-error` : undefined;
  const describedBy = [hintId, errorId].filter(Boolean).join(" ") || undefined;
  return (
    // Grid keeps the label action beside the label visually but after the control in DOM/tab order.
    <div className={cn("grid grid-cols-[1fr_auto] items-baseline gap-x-2 gap-y-1.5 [&>*:not(label,[data-label-action])]:col-span-2", className)}>
      <label htmlFor={fieldId} className="row-start-1 text-sm font-semibold text-ink">
        {label}
      </label>
      {children({ id: fieldId, describedBy, invalid: Boolean(error) })}
      {labelAction && (
        <div data-label-action className="col-start-2 row-start-1">
          {labelAction}
        </div>
      )}
      {hint && !error && (
        <p id={hintId} className="text-sm text-ink-muted">
          {hint}
        </p>
      )}
      {error && (
        <p id={errorId} className="text-sm font-medium text-danger-ink dark:text-danger" role="alert">
          {error}
        </p>
      )}
    </div>
  );
}

export const Input = forwardRef<HTMLInputElement, InputHTMLAttributes<HTMLInputElement>>(function Input({ className, ...props }, ref) {
  return <input ref={ref} className={cn(control, "h-12", className)} {...props} />;
});

export const Textarea = forwardRef<HTMLTextAreaElement, TextareaHTMLAttributes<HTMLTextAreaElement>>(function Textarea({ className, ...props }, ref) {
  return <textarea ref={ref} className={cn(control, "min-h-28 resize-y py-3 leading-relaxed", className)} {...props} />;
});

export const PasswordInput = forwardRef<HTMLInputElement, InputHTMLAttributes<HTMLInputElement> & { showLabel: string; hideLabel: string }>(
  function PasswordInput({ className, showLabel, hideLabel, ...props }, ref) {
    const [visible, setVisible] = useState(false);
    return (
      <div className="relative">
        <Input ref={ref} type={visible ? "text" : "password"} className={cn("pr-12", className)} {...props} />
        <button
          type="button"
          onClick={() => setVisible((v) => !v)}
          className="absolute inset-y-0 right-1 my-auto flex size-10 items-center justify-center rounded-control text-ink-muted hover:text-ink"
          aria-label={visible ? hideLabel : showLabel}
          aria-pressed={visible}
        >
          {visible ? <EyeOff className="size-5" aria-hidden /> : <Eye className="size-5" aria-hidden />}
        </button>
      </div>
    );
  },
);
