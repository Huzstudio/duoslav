"use client";

import Link from "next/link";
import { handoffEmail } from "@/lib/email-handoff";
import { useRouter } from "next/navigation";
import { useState } from "react";
import { AuthLayout } from "@/components/auth/auth-layout";
import { OAuthButtons } from "@/components/auth/oauth-buttons";
import { Turnstile } from "@/components/auth/turnstile";
import { useProtectedSubmit } from "@/components/auth/use-protected-submit";
import { Alert, Button, errorMessage, Field, Input, PasswordInput } from "@/components/ui";
import { useI18n } from "@/i18n/provider";
import { isApiError } from "@/lib/api/errors";
import { useApi } from "@/providers/api";
import { useSession } from "@/providers/session";

export default function RegisterPage() {
  const { m, f, locale } = useI18n();
  const api = useApi();
  const { refresh } = useSession();
  const router = useRouter();
  const [email, setEmail] = useState("");
  const [password, setPassword] = useState("");
  const form = useProtectedSubmit();
  const fields = isApiError(form.error) ? form.error.fields : {};
  const min = api.capabilities.passwordMinLength;
  const hint = f(m.auth.passwordHint, { n: min });
  const tooShort = password.length > 0 && password.length < min;

  const onSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    if (tooShort) return;
    void form.submit(async (turnstileToken) => {
      const timezone = Intl.DateTimeFormat().resolvedOptions().timeZone;
      const res = await api.register({ email: email.trim(), password, locale, timezone, turnstileToken });
      if (res.verificationRequired) {
        handoffEmail(email);
        router.replace("/verify-email");
      } else {
        await refresh();
        router.replace("/onboarding");
      }
    });
  };

  return (
    <AuthLayout
      title={m.auth.createTitle}
      subtitle={m.auth.createSub}
      footer={
        <>
          {m.auth.haveAccount}{" "}
          <Link href="/login" className="font-bold text-brand-strong hover:underline dark:text-brand-ink">
            {m.auth.signIn}
          </Link>
        </>
      }
    >
      <form onSubmit={onSubmit} className="flex flex-col gap-4" noValidate>
        {form.error != null && (
          <Alert tone="danger" live>
            {errorMessage(form.error, m)}
          </Alert>
        )}
        <Field label={m.auth.email} error={fields.email}>
          {(p) => (
            <Input
              id={p.id}
              aria-describedby={p.describedBy}
              aria-invalid={p.invalid}
              type="email"
              autoComplete="email"
              inputMode="email"
              required
              placeholder={m.auth.emailPlaceholder}
              value={email}
              onChange={(e) => setEmail(e.target.value)}
            />
          )}
        </Field>
        <Field label={m.auth.password} hint={hint} error={tooShort ? hint : fields.password ? m.errors.validation : undefined}>
          {(p) => (
            <PasswordInput
              id={p.id}
              aria-describedby={p.describedBy}
              aria-invalid={p.invalid}
              autoComplete="new-password"
              required
              minLength={min}
              maxLength={128}
              placeholder={m.auth.passwordPlaceholder}
              value={password}
              onChange={(e) => setPassword(e.target.value)}
              showLabel={m.auth.showPassword}
              hideLabel={m.auth.hidePassword}
            />
          )}
        </Field>
        <Turnstile onHandle={form.onHandle} action="register" onChange={form.onChange} />
        {form.showRequired && (
          <p className="text-sm font-medium text-danger-ink dark:text-danger" role="alert">
            {m.turnstile.required}
          </p>
        )}
        <Button type="submit" size="lg" block loading={form.pending} disabled={!form.canSubmit || !email || password.length < min}>
          {m.auth.signUp}
        </Button>
        <p className="text-center text-xs text-ink-subtle">{m.auth.terms}</p>
      </form>
      <OAuthButtons />
    </AuthLayout>
  );
}
