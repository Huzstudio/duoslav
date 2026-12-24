"use client";

import { KeyRound } from "lucide-react";
import { handoffEmail } from "@/lib/email-handoff";
import Link from "next/link";
import { useRouter } from "next/navigation";
import { useState } from "react";
import { AuthLayout } from "@/components/auth/auth-layout";
import { Turnstile } from "@/components/auth/turnstile";
import { useProtectedSubmit } from "@/components/auth/use-protected-submit";
import { Alert, Button, errorMessage, Field, Input } from "@/components/ui";
import { useI18n } from "@/i18n/provider";
import { useApi } from "@/providers/api";

export default function ForgotPasswordPage() {
  const { m } = useI18n();
  const api = useApi();
  const router = useRouter();
  const [email, setEmail] = useState("");
  const form = useProtectedSubmit();
  const onSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    void form.submit(async (turnstileToken) => {
      await api.requestPasswordReset({ email: email.trim(), turnstileToken });
      handoffEmail(email);
      router.push("/check-email");
    });
  };
  return (
    <AuthLayout
      icon={<KeyRound aria-hidden />}
      title={m.auth.forgotTitle}
      subtitle={m.auth.forgotSub}
      footer={
        <Link href="/login" className="font-bold text-brand-strong hover:underline dark:text-brand-ink">
          {m.auth.backToSignIn}
        </Link>
      }
    >
      <form onSubmit={onSubmit} className="flex flex-col gap-4" noValidate>
        {form.error != null && (
          <Alert tone="danger" live>
            {errorMessage(form.error, m)}
          </Alert>
        )}
        <Field label={m.auth.email}>
          {(p) => (
            <Input
              id={p.id}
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
        <Turnstile onHandle={form.onHandle} action="password_reset" onChange={form.onChange} />
        {form.showRequired && (
          <p className="text-sm font-medium text-danger-ink dark:text-danger" role="alert">
            {m.turnstile.required}
          </p>
        )}
        <Button type="submit" size="lg" block loading={form.pending} disabled={!form.canSubmit || !email}>
          {m.auth.sendReset}
        </Button>
      </form>
    </AuthLayout>
  );
}
