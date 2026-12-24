"use client";

import { useCallback, useState } from "react";
import { isApiError } from "@/lib/api/errors";
import type { TurnstileHandle, TurnstileStatus } from "./turnstile";
import { turnstileAllows } from "./turnstile";

/**
 * Shared state for Turnstile-protected forms: tracks the token, blocks submission
 * until the widget allows it, and resets the widget after every attempt because
 * tokens are single-use. Form field state is owned by the page and never cleared here.
 */
export function useProtectedSubmit() {
  const [widget, setWidget] = useState<TurnstileHandle | null>(null);
  const [token, setToken] = useState<string | null>(null);
  const [status, setStatus] = useState<TurnstileStatus>("loading");
  const [pending, setPending] = useState(false);
  const [error, setError] = useState<unknown>(null);
  const [showRequired, setShowRequired] = useState(false);

  const onChange = useCallback((t: string | null, s: TurnstileStatus) => {
    setToken(t);
    setStatus(s);
    if (t) setShowRequired(false);
  }, []);

  const submit = useCallback(
    async (run: (turnstileToken: string | null) => Promise<void>) => {
      if (!turnstileAllows(status, token)) {
        setShowRequired(true);
        return;
      }
      setPending(true);
      setError(null);
      try {
        await run(token);
      } catch (e) {
        setError(e);
        if (isApiError(e) && e.code === "unauthorized") return;
      } finally {
        setPending(false);
        if (status !== "dev_skipped") widget?.reset();
      }
    },
    [status, token, widget],
  );

  return { onHandle: setWidget, onChange, submit, pending, error, setError, showRequired, canSubmit: status !== "not_configured" };
}
