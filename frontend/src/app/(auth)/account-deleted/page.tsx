"use client";

import { CircleCheck } from "lucide-react";
import { useSearchParams } from "next/navigation";
import { Suspense } from "react";
import { AuthLayout } from "@/components/auth/auth-layout";
import { Alert, ButtonLink } from "@/components/ui";
import { useI18n } from "@/i18n/provider";

/** Outcome of account deletion, including provider cleanup the backend reports as still pending. */
function Deleted() {
  const { m } = useI18n();
  const pending = useSearchParams().get("cleanup") === "pending";
  return (
    <AuthLayout icon={<CircleCheck aria-hidden />} title={m.profile.deletedTitle} subtitle={m.profile.deletedBody}>
      {pending && <Alert tone="info">{m.profile.deletedCleanupPending}</Alert>}
      <ButtonLink href="/register" variant="secondary" size="lg" block>
        {m.auth.signUp}
      </ButtonLink>
    </AuthLayout>
  );
}

export default function AccountDeletedPage() {
  return (
    <Suspense>
      <Deleted />
    </Suspense>
  );
}
