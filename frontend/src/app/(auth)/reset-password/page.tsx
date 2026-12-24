"use client";

import { CircleCheck, Clock, LockKeyhole } from "lucide-react";
import { useFragmentToken } from "@/lib/hooks/use-fragment-token";
import { Suspense, useState } from "react";
import { AuthLayout } from "@/components/auth/auth-layout";
import { Alert, Button, ButtonLink, errorMessage, Field, PasswordInput } from "@/components/ui";
import { useI18n } from "@/i18n/provider";
import { isApiError } from "@/lib/api/errors";
import { useApi } from "@/providers/api";

function Reset() {
  const { m, f } = useI18n();
  const api = useApi();
  const token = useFragmentToken();
  const [password, setPassword] = useState("");
  const [pending, setPending] = useState(false);
  const [error, setError] = useState<unknown>(null);
  const [done, setDone] = useState(false);
  const min = api.capabilities.passwordMinLength;
  const expired = token === null || (isApiError(error) && ["expired_token", "not_found", "conflict"].includes(error.code));

  if (done)
    return (
      <AuthLayout icon={<CircleCheck aria-hidden />} title={m.auth.passwordUpdated} subtitle={m.auth.passwordUpdatedSub}>
        <ButtonLink href="/login" size="lg" block>
          {m.auth.signIn}
        </ButtonLink>
      </AuthLayout>
    );
  if (token === undefined) return <AuthLayout title={m.auth.resetTitle} />;
  if (expired)
    return (
      <AuthLayout icon={<Clock aria-hidden />} title={m.auth.linkExpired} subtitle={m.auth.linkExpiredSub}>
        <ButtonLink href="/forgot-password" size="lg" block>
          {m.auth.sendReset}
        </ButtonLink>
      </AuthLayout>
    );
  return (
    <AuthLayout icon={<LockKeyhole aria-hidden />} title={m.auth.resetTitle} subtitle={m.auth.resetSub}>
      <form
        className="flex flex-col gap-4"
        noValidate
        onSubmit={async (e) => {
          e.preventDefault();
          setPending(true);
          setError(null);
          try {
            await api.resetPassword({ token: token!, password });
            setDone(true);
          } catch (err) {
            setError(err);
          } finally {
            setPending(false);
          }
        }}
      >
        {error != null && (
          <Alert tone="danger" live>
            {errorMessage(error, m)}
          </Alert>
        )}
        <Field label={m.auth.newPassword} hint={f(m.auth.passwordHint, { n: min })}>
          {(p) => (
            <PasswordInput
              id={p.id}
              aria-describedby={p.describedBy}
              autoComplete="new-password"
              minLength={min}
              maxLength={128}
              value={password}
              onChange={(e) => setPassword(e.target.value)}
              showLabel={m.auth.showPassword}
              hideLabel={m.auth.hidePassword}
            />
          )}
        </Field>
        <Button type="submit" size="lg" block loading={pending} disabled={password.length < min}>
          {m.auth.updatePassword}
        </Button>
      </form>
    </AuthLayout>
  );
}

export default function ResetPasswordPage() {
  return (
    <Suspense>
      <Reset />
    </Suspense>
  );
}
