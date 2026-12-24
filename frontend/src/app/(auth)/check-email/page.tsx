"use client";

import { MailCheck } from "lucide-react";
import { useHandoffEmail } from "@/lib/email-handoff";
import { Suspense } from "react";
import { AuthLayout } from "@/components/auth/auth-layout";
import { ButtonLink } from "@/components/ui";
import { useI18n } from "@/i18n/provider";

function CheckEmail() {
  const { m, f } = useI18n();
  const email = useHandoffEmail();
  return (
    <AuthLayout icon={<MailCheck aria-hidden />} title={m.auth.checkEmailTitle} subtitle={f(m.auth.checkEmailSub, { email })}>
      <ButtonLink href="/login" variant="secondary" size="lg" block>
        {m.auth.backToSignIn}
      </ButtonLink>
    </AuthLayout>
  );
}

export default function CheckEmailPage() {
  return (
    <Suspense>
      <CheckEmail />
    </Suspense>
  );
}
