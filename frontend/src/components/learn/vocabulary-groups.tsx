"use client";

import Link from "next/link";
import { useState } from "react";
import { Badge, ErrorState, PageLoading, ProgressBar, Segmented } from "@/components/ui";
import { useI18n } from "@/i18n/provider";
import { useQuery } from "@/lib/hooks/use-query";
import { useApi } from "@/providers/api";

/** Ten-word groups per level; each opens the group's cards and staged study. */
export function VocabularyGroups() {
  const { m, f } = useI18n();
  const api = useApi();
  const q = useQuery(() => api.vocabularyGroups(), [api]);
  const [level, setLevel] = useState<string | null>(null);
  if (q.error) return <ErrorState error={q.error} onRetry={q.reload} />;
  if (!q.data) return <PageLoading />;
  const levels = [...new Set(q.data.map((g) => g.levelCefr))];
  // Default to the first level that still has words to learn.
  const current = level ?? q.data.find((g) => g.learned < g.size)?.levelCefr ?? levels[0] ?? "";
  const groups = q.data.filter((g) => g.levelCefr === current);
  return (
    <section className="flex flex-col gap-4">
      <h2 className="text-lg font-extrabold">{m.vocabulary.groups}</h2>
      <Segmented value={current} onChange={setLevel} options={levels.map((l) => ({ value: l, label: l }))} label={m.vocabulary.level} />
      <ul className="grid gap-3 sm:grid-cols-2">
        {groups.map((g, i) => (
          <li key={g.id}>
            <Link
              href={`/vocabulary/${encodeURIComponent(g.id)}`}
              className="flex h-full flex-col gap-2 rounded-card border border-line bg-surface p-4 hover:border-brand/50"
            >
              <div className="flex items-center justify-between gap-2">
                <span className="font-extrabold">{f(m.vocabulary.groupTitle, { n: i + 1 })}</span>
                {g.due > 0 && <Badge tone="warning">{f(m.vocabulary.dueCount, { n: g.due })}</Badge>}
              </div>
              <p className="line-clamp-2 text-sm text-ink-muted">{g.lessons.join(" · ")}</p>
              <ProgressBar
                value={g.learned}
                max={g.size}
                tone="success"
                className="mt-auto h-2"
                label={f(m.vocabulary.learnedOf, { n: g.learned, total: g.size })}
              />
              <p className="text-xs text-ink-subtle">{f(m.vocabulary.groupCounts, { learned: g.learned, learning: g.learning, fresh: g.new })}</p>
            </Link>
          </li>
        ))}
      </ul>
    </section>
  );
}
