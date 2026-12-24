"use client";

import { useRouter } from "next/navigation";
import { useEffect } from "react";
import { Spinner } from "@/components/ui";
import { useSession } from "@/providers/session";

export default function Index() {
  const { user, status } = useSession();
  const router = useRouter();
  useEffect(() => {
    if (status !== "ready") return;
    router.replace(!user ? "/login" : user.onboarded ? "/home" : "/onboarding");
  }, [user, status, router]);
  return (
    <main className="flex min-h-dvh items-center justify-center text-brand">
      <Spinner className="size-8" />
    </main>
  );
}
