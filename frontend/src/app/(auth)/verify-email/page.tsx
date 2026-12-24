"use client";

import { CircleCheck, Clock, Mail } from "lucide-react";
import { useHandoffEmail } from "@/lib/email-handoff";
import { useFragmentToken } from "@/lib/hooks/use-fragment-token";
import { Suspense, useEffect, useRef, useState } from "react";
import { AuthLayout } from "@/components/auth/auth-layout";
import { Turnstile } from "@/components/auth/turnstile";
import { useProtectedSubmit } from "@/components/auth/use-protected-submit";
import { Alert, Button, ButtonLink, errorMessage, Field, Input, Spinner } from "@/components/ui";
import { useI18n } from "@/i18n/provider";
import { isApiError } from "@/lib/api/errors";
import { useApi } from "@/providers/api";

function Resend({ initialEmail }: { initialEmail: string }) {
  const { m } = useI18n();
  const api = useApi();
  const [email, setEmail] = useState(initialEmail);
  const [sent, setSent] = useState(false);
  const form = useProtectedSubmit();
  return (
    <form
      className="flex flex-col gap-4"
      noValidate
      onSubmit={(e) => {
        e.preventDefault();
        void form.submit(async (turnstileToken) => {
          await api.resendVerification({ email: email.trim(), turnstileToken });
          setSent(true);
        });
      }}
    >
      {sent && (
        <Alert tone="success" live>
          {m.auth.resent}
        </Alert>
      )}
      {form.error != null && (
        <Alert tone="danger" live>
          {errorMessage(form.error, m)}
        </Alert>
      )}
      <Field label={m.auth.email}>
        {(p) => <Input id={p.id} type="email" autoComplete="email" value={email} onChange={(e) => setEmail(e.target.value)} />}
      </Field>
      <Turnstile onHandle={form.onHandle} action="verification_resend" onChange={form.onChange} />
      {form.showRequired && (
        <p className="text-sm font-medium text-danger-ink dark:text-danger" role="alert">
          {m.turnstile.required}
        </p>
      )}
      <Button type="submit" variant="secondary" size="lg" block loading={form.pending} disabled={!form.canSubmit || !email}>
        {m.auth.resendVerification}
      </Button>
    </form>
  );
}

function Verify() {
  const { m, f } = useI18n();
  const api = useApi();
  const token = useFragmentToken();
  const email = useHandoffEmail();
  const [state, setState] = useState<"verifying" | "done" | "expired" | "error">("verifying");
  const [error, setError] = useState<unknown>(null);
  const started = useRef(false);
  useEffect(() => {
    if (!token || started.current) return;
    started.current = true;
    api.verifyEmail({ token }).then(
      () => setState("done"),
      (e) => {
        setError(e);
        setState(isApiError(e) && ["expired_token", "not_found", "conflict", "validation"].includes(e.code) ? "expired" : "error");
      },
    );
  }, [api, token]);

  if (token === undefined) return <AuthLayout title={m.auth.verifying} />;
  if (!token)
    return (
      <AuthLayout icon={<Mail aria-hidden />} title={m.auth.verifyTitle} subtitle={f(m.auth.verifySub, { email })}>
        <Resend initialEmail={email} />
      </AuthLayout>
    );
  if (state === "verifying")
    return (
      <AuthLayout title={m.auth.verifying}>
        <div className="flex justify-center text-brand">
          <Spinner className="size-8" label={m.auth.verifying} />
        </div>
      </AuthLayout>
    );
  if (state === "done")
    return (
      <AuthLayout icon={<CircleCheck aria-hidden />} title={m.auth.verified} subtitle={m.auth.verifiedSub}>
        <ButtonLink href="/login" size="lg" block>
          {m.auth.signIn}
        </ButtonLink>
      </AuthLayout>
    );
  return (
    <AuthLayout
      icon={<Clock aria-hidden />}
      title={state === "expired" ? m.auth.linkExpired : m.errors.title}
      subtitle={state === "expired" ? m.auth.linkExpiredSub : errorMessage(error, m)}
    >
      <Resend initialEmail={email} />
    </AuthLayout>
  );
}

export default function VerifyEmailPage() {
  return (
    <Suspense>
      <Verify />
    </Suspense>
  );
}
