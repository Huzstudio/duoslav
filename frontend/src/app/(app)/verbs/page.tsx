"use client";
import { useState } from "react";
import { Card, ErrorState, PageLoading, SectionHeading } from "@/components/ui";
import { SpeakButton } from "@/components/media/speak-button";
import { AudioControls } from "@/components/media/audio-controls";
import { useI18n } from "@/i18n/provider";
import { useApi } from "@/providers/api";
import { useQuery } from "@/lib/hooks/use-query";
export default function VerbsPage() {
  const api = useApi(),
    { locale } = useI18n(),
    ru = locale === "ru",
    q = useQuery(() => api.irregularVerbs(), [api, locale]);
  const [search, setSearch] = useState("");
  return (
    <div className="flex flex-col gap-5">
      <SectionHeading
        title={ru ? "Неправильные глаголы" : "Düzensiz fiiller"}
        description={
          ru ? "Начальная форма, прошедшее время и причастие. Слушайте формы и значение." : "Fiilin yalın, geçmiş ve üçüncü hâlini anlamıyla birlikte dinle."
        }
      />
      <label className="flex flex-col gap-2 font-bold">
        {ru ? "Поиск" : "Ara"}
        <input value={search} onChange={(e) => setSearch(e.target.value)} className="min-h-12 rounded-control border border-line bg-surface px-3" />
      </label>
      {q.error ? (
        <ErrorState error={q.error} onRetry={q.reload} />
      ) : !q.data ? (
        <PageLoading />
      ) : (
        <>
          <p className="text-sm text-ink-muted">
            {q.data.items.length} {ru ? "глаголов" : "fiil"}
          </p>
          {q.data.items
            .filter((v) => `${v.base} ${v.past} ${v.participle} ${v.meaning}`.toLocaleLowerCase(locale).includes(search.toLocaleLowerCase(locale)))
            .map((v) => (
              <Card key={v.base} className="flex flex-col gap-3">
                <div className="grid grid-cols-3 gap-3">
                  {[v.base, v.past, v.participle].map((form, index) => (
                    <div key={index}>
                      <p className="text-xs text-ink-muted">{index === 0 ? (ru ? "Начальная" : "Yalın") : index === 1 ? "Past Simple" : "Past participle"}</p>
                      <div className="flex flex-wrap items-center gap-1">
                        <p lang="en" className="font-bold">
                          {form}
                        </p>
                        <SpeakButton text={v.base === "read" && index > 0 ? (index === 1 ? "I read it yesterday." : "I have read it.") : form} />
                      </div>
                    </div>
                  ))}
                </div>
                <div className="flex items-center gap-3">
                  <p className="flex-1">{v.meaning}</p>
                  {v.audio && <AudioControls compact variant="us" audio={{ src: v.audio.url, slowSrc: v.audio.slow_url }} />}
                </div>
                {v.base === "read" && (
                  <p className="text-sm text-ink-muted" lang="en">
                    Past: I read it yesterday. · Participle: I have read it.
                  </p>
                )}
              </Card>
            ))}
        </>
      )}
    </div>
  );
}
