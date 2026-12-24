"use client";
import { Suspense } from "react";
import { RequireAuth } from "@/components/shell/require-auth";
import { PageLoading } from "@/components/ui";
import { WritingWorkspace } from "@/components/writing/workspace";
export default function WritingPage() {
  return (
    <RequireAuth>
      <Suspense fallback={<PageLoading />}>
        <WritingWorkspace />
      </Suspense>
    </RequireAuth>
  );
}
