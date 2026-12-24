"use client";

import Link from "next/link";
import { Badge, Card, CardTitle, ProgressBar } from "@/components/ui";
import { useI18n } from "@/i18n/provider";
import type { LearningProfile, SkillKey, TopicBand, TopicInsight } from "@/lib/api";

const skillOrder: SkillKey[] = ["grammar", "vocabulary", "reading", "listening", "speaking", "writing"];
const bandTone: Record<TopicBand, "danger" | "warning" | "info" | "success" | "brand"> = {
  weak: "danger",
  developing: "warning",
  good: "info",
  strong: "success",
  mastered: "brand",
};

function Topics({ title, topics }: { title: string; topics: TopicInsight[] }) {
  const { m, f } = useI18n();
  if (!topics.length) return null;
  return (
    <section className="flex flex-col gap-3">
      <h3 className="text-sm font-black tracking-wide text-ink-subtle uppercase">{title}</h3>
      <ul className="flex flex-col gap-3">
        {topics.map((t) => (
          <li key={t.lessonId}>
            <div className="mb-1 flex items-baseline justify-between gap-2">
              <Link href={`/lesson/${encodeURIComponent(t.lessonId)}`} className="min-w-0 truncate font-bold hover:underline">
                {t.title}
              </Link>
              <Badge tone={bandTone[t.band]}>{m.learning.bands[t.band]}</Badge>
            </div>
            <ProgressBar value={t.mastery} max={100} label={f(m.learning.masteryLabel, { title: t.title, n: t.mastery })} />
            {t.commonError && <p className="mt-1 text-sm text-ink-muted">{m.learning.errorTypes[t.commonError]}</p>}
          </li>
        ))}
      </ul>
    </section>
  );
}

/** What the engine knows about the learner: skills, weak/strong/due topics and frequent errors. */
export function LearningProfileCard({ profile }: { profile: LearningProfile }) {
  const { m, f } = useI18n();
  const empty = !profile.weakTopics.length && !profile.strongTopics.length && !profile.reviewTopics.length;
  return (
    <Card className="flex flex-col gap-6">
      <CardTitle>{m.learning.profileTitle}</CardTitle>
      <ul className="grid gap-3 sm:grid-cols-2">
        {skillOrder.map((k) => {
          const v = profile.skills[k];
          return (
            <li key={k}>
              <div className="mb-1 flex items-baseline justify-between gap-2">
                <span className="font-bold">{m.learning.skills[k]}</span>
                <span className="text-sm text-ink-muted tabular-nums">{v === null ? m.learning.notMeasured : `${Math.round(v)}/100`}</span>
              </div>
              {v !== null && <ProgressBar value={v} max={100} label={f(m.learning.masteryLabel, { title: m.learning.skills[k], n: Math.round(v) })} />}
            </li>
          );
        })}
      </ul>
      {profile.weakConcepts.length > 0 && (
        <section className="flex flex-col gap-3">
          <h3 className="text-sm font-black tracking-wide text-ink-subtle uppercase">{m.learning.weakConcepts}</h3>
          <ul className="flex flex-col gap-3">
            {profile.weakConcepts.map((c) => (
              <li key={c.id}>
                <div className="mb-1 flex items-baseline justify-between gap-2">
                  <span className="min-w-0 truncate font-bold">{c.title}</span>
                  <span className="text-sm text-ink-muted tabular-nums">{c.score}/100</span>
                </div>
                <ProgressBar value={c.score} max={100} label={f(m.learning.masteryLabel, { title: c.title, n: c.score })} />
              </li>
            ))}
          </ul>
        </section>
      )}
      {empty ? (
        <p className="text-ink-muted">{m.learning.noTopics}</p>
      ) : (
        <>
          <Topics title={m.learning.weakTopics} topics={profile.weakTopics} />
          <Topics title={m.learning.reviewTopics} topics={profile.reviewTopics} />
          <Topics title={m.learning.strongTopics} topics={profile.strongTopics} />
        </>
      )}
      {profile.errors.length > 0 && (
        <section className="flex flex-col gap-2">
          <h3 className="text-sm font-black tracking-wide text-ink-subtle uppercase">{m.learning.errorsTitle}</h3>
          <ul className="flex flex-col gap-1">
            {profile.errors.map((e) => (
              <li key={e.type} className="flex justify-between gap-2">
                <span>{m.learning.errorTypes[e.type]}</span>
                <span className="font-bold tabular-nums">{e.count}</span>
              </li>
            ))}
          </ul>
        </section>
      )}
      <p className="text-sm text-ink-muted">{m.learning.profileBasis}</p>
    </Card>
  );
}
