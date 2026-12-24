"use client";

import Link from "next/link";
import { handoffEmail } from "@/lib/email-handoff";
import { useRouter, useSearchParams } from "next/navigation";
import { Suspense, useState } from "react";
import { AuthLayout } from "@/components/auth/auth-layout";
import { OAuthButtons } from "@/components/auth/oauth-buttons";
import { Turnstile } from "@/components/auth/turnstile";
import { useProtectedSubmit } from "@/components/auth/use-protected-submit";
import { Alert, Button, errorMessage, Field, Input, PasswordInput } from "@/components/ui";
import { useI18n } from "@/i18n/provider";
import { isApiError } from "@/lib/api/errors";
import { useApi } from "@/providers/api";
import { useSession } from "@/providers/session";

function LoginForm() {
  const { m, f } = useI18n();
  const api = useApi();
  const { setUser } = useSession();
  const router = useRouter();
  const next = useSearchParams().get("next");
  const [email, setEmail] = useState("");
  const [password, setPassword] = useState("");
  const form = useProtectedSubmit();
  const err = form.error;
  const unverified = isApiError(err) && err.code === "email_not_verified";

  const onSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    void form.submit(async (turnstileToken) => {
      const user = await api.login({ email: email.trim(), password, turnstileToken });
      setUser(user);
      router.replace(!user.onboarded ? "/onboarding" : next?.startsWith("/") ? next : "/home");
    });
  };

  return (
    <AuthLayout
      title={f(m.auth.welcome, { app: m.app.name })}
      subtitle={m.auth.welcomeSub}
      footer={
        <>
          {m.auth.noAccount}{" "}
          <Link href="/register" className="font-bold text-brand-strong hover:underline dark:text-brand-ink">
            {m.auth.signUp}
          </Link>
        </>
      }
    >
      <form onSubmit={onSubmit} className="flex flex-col gap-4" noValidate>
        {err != null && (
          <Alert tone="danger" live>
            {isApiError(err) && err.code === "unauthorized" ? m.auth.invalidCredentials : unverified ? m.auth.emailNotVerified : errorMessage(err, m)}
            {unverified && (
              <Link className="mt-1 block font-bold underline" href="/verify-email" onClick={() => handoffEmail(email)}>
                {m.auth.resendVerification}
              </Link>
            )}
          </Alert>
        )}
        <Field label={m.auth.email}>
          {(p) => (
            <Input
              id={p.id}
              aria-describedby={p.describedBy}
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
        <Field
          label={m.auth.password}
          labelAction={
            <Link href="/forgot-password" className="text-sm font-semibold text-brand-strong hover:underline dark:text-brand-ink">
              {m.auth.forgot}
            </Link>
          }
        >
          {(p) => (
            <PasswordInput
              id={p.id}
              aria-describedby={p.describedBy}
              autoComplete="current-password"
              required
              placeholder={m.auth.passwordPlaceholder}
              value={password}
              onChange={(e) => setPassword(e.target.value)}
              showLabel={m.auth.showPassword}
              hideLabel={m.auth.hidePassword}
            />
          )}
        </Field>
        <Turnstile onHandle={form.onHandle} action="login" onChange={form.onChange} />
        {form.showRequired && (
          <p className="text-sm font-medium text-danger-ink dark:text-danger" role="alert">
            {m.turnstile.required}
          </p>
        )}
        <Button type="submit" size="lg" block loading={form.pending} disabled={!form.canSubmit || !email || !password}>
          {m.auth.signIn}
        </Button>
      </form>
      <OAuthButtons />
    </AuthLayout>
  );
}

export default function LoginPage() {
  return (
    <Suspense>
      <LoginForm />
    </Suspense>
  );
}
