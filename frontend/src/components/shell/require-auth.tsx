"use client";

import { usePathname, useRouter } from "next/navigation";
import { useEffect, type ReactNode } from "react";
import { ErrorState, Spinner } from "@/components/ui";
import type { Role } from "@/lib/api";
import { ApiError } from "@/lib/api/errors";
import { useApi } from "@/providers/api";
import { useSession } from "@/providers/session";

/**
 * Client-side routing guard for a better experience only. Every protected API call is
 * authorized by the backend; this never substitutes for that check.
 */
export function RequireAuth({
  children,
  onboarding = "required",
  roles,
  onboardedTarget = "/home",
}: {
  children: ReactNode;
  onboarding?: "required" | "pending" | "any";
  roles?: Role[];
  /** Where an already-onboarded user is sent from onboarding-only pages. */
  onboardedTarget?: string;
}) {
  const { user, status, error, refresh } = useSession();
  const api = useApi();
  const router = useRouter();
  const path = usePathname();
  const needsLogin = status === "ready" && !user;
  const needsOnboarding = user && onboarding === "required" && !user.onboarded;
  const alreadyOnboarded = user && onboarding === "pending" && user.onboarded;
  useEffect(() => {
    if (needsLogin) router.replace(`/login?next=${encodeURIComponent(path)}`);
    else if (needsOnboarding) router.replace("/onboarding");
    else if (alreadyOnboarded) router.replace(onboardedTarget);
  }, [needsLogin, needsOnboarding, alreadyOnboarded, router, path, onboardedTarget]);
  if (status === "error")
    return (
      <main className="mx-auto max-w-md p-6">
        <ErrorState error={error} onRetry={refresh} />
      </main>
    );
  if (!user || needsOnboarding || alreadyOnboarded)
    return (
      <div className="flex min-h-[60dvh] items-center justify-center text-brand">
        <Spinner className="size-8" />
      </div>
    );
  // Without reported roles the page renders and every staff request is authorized by the backend.
  if (roles && api.capabilities.roles && !roles.some((r) => user.roles.includes(r)))
    return (
      <main className="mx-auto max-w-md p-6">
        <ErrorState error={new ApiError("forbidden", "Forbidden", 403)} />
      </main>
    );
  return <>{children}</>;
}
