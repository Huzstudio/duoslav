"use client";

import { RefreshCw, ShieldCheck } from "lucide-react";
import { useCallback, useEffect, useRef, useState } from "react";
import { Alert, Button, Spinner } from "@/components/ui";
import { useI18n } from "@/i18n/provider";
import { useApi } from "@/providers/api";

/**
 * Cloudflare Turnstile widget. It only obtains a token; the Rust backend validates it
 * through Siteverify (hostname + action) before the protected action. No bypass:
 * without a site key in real-API mode the form cannot be submitted.
 */
/** Must equal the actions the backend checks in Siteverify (docs/OPERATIONS.md). */
export type TurnstileAction = "login" | "register" | "password_reset" | "verification_resend";
export type TurnstileStatus = "loading" | "ready" | "verified" | "expired" | "error" | "not_configured" | "dev_skipped";
export type TurnstileHandle = { reset: () => void };

type TurnstileApi = {
  render: (el: HTMLElement, opts: Record<string, unknown>) => string;
  reset: (id: string) => void;
  remove: (id: string) => void;
};
declare global {
  interface Window {
    turnstile?: TurnstileApi;
  }
}

const SCRIPT_SRC = "https://challenges.cloudflare.com/turnstile/v0/api.js?render=explicit";
let scriptPromise: Promise<void> | null = null;
function loadScript() {
  scriptPromise ??= new Promise<void>((resolve, reject) => {
    if (window.turnstile) return resolve();
    const s = document.createElement("script");
    s.src = SCRIPT_SRC;
    s.async = true;
    s.defer = true;
    s.onload = () => resolve();
    s.onerror = () => {
      scriptPromise = null;
      reject(new Error("turnstile script failed"));
    };
    document.head.appendChild(s);
  });
  return scriptPromise;
}

const SITE_KEY = process.env.NEXT_PUBLIC_TURNSTILE_SITE_KEY ?? "";

type TurnstileProps = {
  action: TurnstileAction;
  onChange: (token: string | null, status: TurnstileStatus) => void;
  /** Receives a handle so the owning form can request a fresh token after each attempt. */
  onHandle?: (handle: TurnstileHandle) => void;
};

export function Turnstile({ action, onChange, onHandle }: TurnstileProps) {
  const api = useApi();
  const { m, locale } = useI18n();
  const box = useRef<HTMLDivElement>(null);
  const widget = useRef<string | null>(null);
  const [status, setStatus] = useState<TurnstileStatus>(api.mode === "fixtures" ? "dev_skipped" : SITE_KEY ? "loading" : "not_configured");
  const onChangeRef = useRef(onChange);
  useEffect(() => {
    onChangeRef.current = onChange;
  });
  const update = useCallback((token: string | null, s: TurnstileStatus) => {
    setStatus(s);
    onChangeRef.current(token, s);
  }, []);

  useEffect(() => {
    onChangeRef.current(null, status);
    if (status === "dev_skipped" || status === "not_configured") return;
    let cancelled = false;
    loadScript().then(
      () => {
        if (cancelled || !box.current || !window.turnstile) return;
        widget.current = window.turnstile.render(box.current, {
          sitekey: SITE_KEY,
          action,
          language: locale,
          theme: document.documentElement.dataset.theme === "dark" ? "dark" : "light",
          "refresh-expired": "manual",
          callback: (token: string) => update(token, "verified"),
          "expired-callback": () => update(null, "expired"),
          "timeout-callback": () => update(null, "expired"),
          "error-callback": () => {
            update(null, "error");
            return true;
          },
        });
        update(null, "ready");
      },
      () => !cancelled && update(null, "error"),
    );
    return () => {
      cancelled = true;
      if (widget.current && window.turnstile) window.turnstile.remove(widget.current);
      widget.current = null;
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [action, locale]);

  const reset = useCallback(() => {
    if (widget.current && window.turnstile) {
      window.turnstile.reset(widget.current);
      update(null, "ready");
    } else if (status === "error") {
      scriptPromise = null;
      update(null, "loading");
      loadScript().then(
        () => window.location.reload(),
        () => update(null, "error"),
      );
    }
  }, [status, update]);
  useEffect(() => {
    onHandle?.({ reset });
  }, [onHandle, reset]);

  if (status === "dev_skipped") return <Alert tone="warning">{m.turnstile.devSkipped}</Alert>;
  if (status === "not_configured") return <Alert tone="danger">{m.turnstile.notConfigured}</Alert>;
  return (
    <div className="flex flex-col gap-2" aria-label={m.turnstile.label} role="group">
      <div ref={box} className="min-h-[65px]" />
      <p className="sr-only" aria-live="polite">
        {status === "verified" ? m.turnstile.ready : status === "loading" ? m.turnstile.loading : ""}
      </p>
      {status === "loading" && (
        <p className="flex items-center gap-2 text-sm text-ink-muted">
          <Spinner className="size-4" /> {m.turnstile.loading}
        </p>
      )}
      {status === "verified" && (
        <p className="flex items-center gap-2 text-sm text-success-ink dark:text-success">
          <ShieldCheck className="size-4" aria-hidden /> {m.turnstile.ready}
        </p>
      )}
      {(status === "expired" || status === "error") && (
        <Alert
          tone="warning"
          live
          action={
            <Button size="sm" variant="secondary" onClick={reset}>
              <RefreshCw className="size-4" aria-hidden /> {m.turnstile.refresh}
            </Button>
          }
        >
          {status === "expired" ? m.turnstile.expired : m.turnstile.error}
        </Alert>
      )}
    </div>
  );
}

/** Whether a protected form may be submitted with the current widget state. */
export const turnstileAllows = (status: TurnstileStatus, token: string | null) => status === "dev_skipped" || (status === "verified" && !!token);
