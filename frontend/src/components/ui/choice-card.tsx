"use client";

import { CheckCircle2, XCircle } from "lucide-react";
import type { ReactNode } from "react";
import { cn } from "@/lib/cn";

/** Large selectable option used by onboarding and multiple-choice questions. */
export function ChoiceCard({
  selected,
  state,
  onSelect,
  children,
  hint,
  disabled,
  role = "radio",
  icon,
}: {
  selected: boolean;
  state?: "correct" | "incorrect" | null;
  onSelect: () => void;
  children: ReactNode;
  hint?: ReactNode;
  disabled?: boolean;
  role?: "radio" | "checkbox";
  icon?: ReactNode;
}) {
  return (
    <button
      type="button"
      role={role}
      aria-checked={selected}
      disabled={disabled}
      onClick={onSelect}
      className={cn(
        "flex min-h-14 w-full items-center gap-3 rounded-control border-2 bg-surface px-4 py-3 text-left font-semibold text-ink shadow-press transition-[transform,background-color,border-color] active:enabled:translate-y-[2px] active:enabled:shadow-none disabled:cursor-default",
        selected ? "border-accent bg-accent-soft shadow-[0_4px_0_var(--accent)]" : "border-line hover:enabled:bg-surface-muted",
        state === "correct" && "border-success bg-success-soft shadow-[0_4px_0_var(--success)]",
        state === "incorrect" && "border-danger bg-danger-soft shadow-[0_4px_0_var(--danger)]",
      )}
    >
      {icon}
      <span className="min-w-0 flex-1 break-words">{children}</span>
      {state === "correct" && <CheckCircle2 className="size-6 shrink-0 text-success" aria-hidden />}
      {state === "incorrect" && <XCircle className="size-6 shrink-0 text-danger" aria-hidden />}
      {hint && !state && <span className="hidden shrink-0 rounded-md border border-line px-1.5 text-xs font-bold text-ink-subtle sm:inline">{hint}</span>}
    </button>
  );
}
