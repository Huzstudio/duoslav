"use client";

import { FlaskConical } from "lucide-react";
import { useI18n } from "@/i18n/provider";
import { useApi } from "./api";

/** Always visible in fixture mode so fixture data is never mistaken for the real service. */
export function DevFixtureBanner() {
  const api = useApi();
  const { m } = useI18n();
  if (api.mode !== "fixtures") return null;
  return (
    <div role="note" className="relative z-40 flex items-center justify-center gap-2 bg-warning px-3 py-1.5 text-center text-xs font-bold text-[#2a1d00]">
      <FlaskConical className="size-4 shrink-0" aria-hidden /> {m.app.devFixtures}
    </div>
  );
}
