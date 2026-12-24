"use client";

import { Construction } from "lucide-react";
import { EmptyState } from "@/components/ui";
import { useI18n } from "@/i18n/provider";

/** Shown where the backend does not support a feature yet; never replaced by fake data. */
export function NotAvailable({ description }: { description?: string }) {
  const { m } = useI18n();
  return <EmptyState icon={<Construction aria-hidden />} title={m.errors.notAvailableYet} description={description ?? m.errors.notAvailableYetSub} />;
}
