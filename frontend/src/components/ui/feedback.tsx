"use client";

import { AlertTriangle, CheckCircle2, Info, WifiOff, XCircle } from "lucide-react";
import type { ReactNode } from "react";
import { useI18n } from "@/i18n/provider";
import { isApiError } from "@/lib/api/errors";
import { cn } from "@/lib/cn";
import { Button } from "./button";

export type Tone = "info" | "success" | "warning" | "danger";
const toneStyles: Record<Tone, string> = {
  info: "border-info/30 bg-info-soft text-info-ink",
  success: "border-success/30 bg-success-soft text-success-ink",
  warning: "border-warning/40 bg-warning-soft text-warning-ink",
  danger: "border-danger/30 bg-danger-soft text-danger-ink",
};
const toneIcons = { info: Info, success: CheckCircle2, warning: AlertTriangle, danger: XCircle };

/** Inline message. Tone is always paired with an icon and text, never colour alone. */
export function Alert({
  tone = "info",
  title,
  children,
  action,
  className,
  live,
}: {
  tone?: Tone;
  title?: ReactNode;
  children?: ReactNode;
  action?: ReactNode;
  className?: string;
  live?: boolean;
}) {
  const Icon = toneIcons[tone];
  return (
    <div
      role={live ? (tone === "danger" ? "alert" : "status") : undefined}
      className={cn("flex items-start gap-3 rounded-control border px-4 py-3 text-sm", toneStyles[tone], className)}
    >
      <Icon className="mt-0.5 size-5 shrink-0" aria-hidden />
      <div className="min-w-0 flex-1 space-y-1">
        {title && <p className="font-bold">{title}</p>}
        {children && <div className="leading-relaxed">{children}</div>}
      </div>
      {action}
    </div>
  );
}

export function errorMessage(error: unknown, m: ReturnType<typeof useI18n>["m"]) {
  if (!isApiError(error)) return m.errors.server;
  switch (error.code) {
    case "network":
      return typeof navigator !== "undefined" && !navigator.onLine ? m.errors.offline : m.errors.network;
    case "unauthorized":
      return m.errors.unauthorized;
    case "forbidden":
      return m.errors.forbidden;
    case "not_found":
      return m.errors.notFound;
    case "rate_limited":
      return m.errors.rateLimited;
    case "validation":
      return m.errors.validation;
    case "conflict":
      return m.errors.conflict;
    case "not_configured":
      return m.errors.notConfigured;
    case "expired_token":
      return m.errors.expiredToken;
    case "registration_unavailable":
      return m.errors.registrationUnavailable;
    case "activity_unavailable":
      return m.errors.activityUnavailable;
    case "nothing_due":
      return m.errors.nothingDue;
    case "turnstile_failed":
      return m.turnstile.rejected;
    case "turnstile_unavailable":
      return m.turnstile.unavailable;
    default:
      return m.errors.server;
  }
}

export function ErrorState({ error, onRetry, className, children }: { error: unknown; onRetry?: () => void; className?: string; children?: ReactNode }) {
  const { m, f } = useI18n();
  const network = isApiError(error) && error.code === "network";
  const Icon = network ? WifiOff : AlertTriangle;
  return (
    <div role="alert" className={cn("flex flex-col items-center gap-3 rounded-card border border-line bg-surface px-6 py-10 text-center", className)}>
      <span className="flex size-14 items-center justify-center rounded-full bg-danger-soft text-danger">
        <Icon className="size-7" aria-hidden />
      </span>
      <h2 className="text-lg font-extrabold">{m.errors.title}</h2>
      <p className="max-w-sm text-ink-muted">{errorMessage(error, m)}</p>
      {isApiError(error) && error.requestId && <p className="font-mono text-xs text-ink-subtle">{f(m.errors.requestId, { id: error.requestId })}</p>}
      <div className="flex flex-wrap justify-center gap-3">
        {onRetry && (!isApiError(error) || error.retryable) && (
          <Button variant="secondary" onClick={onRetry}>
            {m.common.retry}
          </Button>
        )}
        {children}
      </div>
    </div>
  );
}

export function EmptyState({
  icon,
  title,
  description,
  action,
  className,
}: {
  icon: ReactNode;
  title: string;
  description?: string;
  action?: ReactNode;
  className?: string;
}) {
  return (
    <div className={cn("flex flex-col items-center gap-3 rounded-card border border-dashed border-line-strong px-6 py-12 text-center", className)}>
      <span className="flex size-16 items-center justify-center rounded-full bg-surface-muted text-ink-muted [&_svg]:size-8">{icon}</span>
      <h2 className="text-lg font-extrabold">{title}</h2>
      {description && <p className="max-w-sm text-ink-muted">{description}</p>}
      {action}
    </div>
  );
}

export function Skeleton({ className }: { className?: string }) {
  return <div aria-hidden className={cn("animate-pulse rounded-control bg-surface-sunken/70", className)} />;
}

export function PageLoading() {
  const { m } = useI18n();
  return (
    <div className="space-y-4" role="status" aria-label={m.common.loading}>
      <Skeleton className="h-9 w-2/3" />
      <Skeleton className="h-40 w-full" />
      <div className="grid gap-4 sm:grid-cols-2">
        <Skeleton className="h-28" />
        <Skeleton className="h-28" />
      </div>
    </div>
  );
}
