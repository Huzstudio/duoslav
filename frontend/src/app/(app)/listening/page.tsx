"use client";
import { useState } from "react";
import { useRouter } from "next/navigation";
import { Headphones } from "lucide-react";
import { Alert, Button, ButtonLink, Card, ErrorState, PageLoading, SectionHeading, errorMessage } from "@/components/ui";
import { useI18n } from "@/i18n/provider";
import { useQuery } from "@/lib/hooks/use-query";
import { useApi } from "@/providers/api";
import type { ListeningExercise } from "@/lib/api/types";
const levels = [
  ["P0", "Pre-A1"],
  ["L0", "A1"],
  ["L1", "A2"],
  ["L2", "B1"],
  ["L3", "B2"],
  ["L4", "C1"],
  ["L5", "C2"],
];
export default function ListeningPage() {
  const api = useApi();
  const router = useRouter();
  const { locale, m } = useI18n();
  const ru = locale === "ru";
  const [level, setLevel] = useState("");
  const [exercise, setExercise] = useState<ListeningExercise>("mixed");
  const [starting, setStarting] = useState(false);
  const [error, setError] = useState<unknown>(null);
  const q = useQuery(() => api.listeningCatalogue(level || undefined), [api, level, locale]);
  async function start(lessonId?: string) {
    setStarting(true);
    setError(null);
    try {
      const s = await api.startListening({ level: level || undefined, exercise, lessonId });
      router.push(`/session/${s.id}`);
    } catch (e) {
      setError(e);
      setStarting(false);
    }
  }
  return (
    <div className="flex flex-col gap-6">
      <SectionHeading
        title={ru ? "Аудирование" : "Dinleme"}
        description={
          ru
            ? "Понимание смысла, диктанты и пропуски. До 20 заданий за занятие."
            : "Anlamı seç, duyduğunu yaz ve boşlukları tamamla. Her çalışmada en fazla 20 soru."
        }
      />
      <Card className="flex flex-col gap-4">
        <div className="flex flex-wrap gap-3">
          <label className="flex flex-1 flex-col gap-2 font-bold">
            {ru ? "Уровень" : "Seviye"}
            <select value={level} onChange={(e) => setLevel(e.target.value)} className="min-h-12 rounded-control border border-line bg-surface px-3">
              <option value="">{ru ? "Все уровни" : "Tüm seviyeler"}</option>
              {levels.map(([id, name]) => (
                <option key={id} value={id}>
                  {name}
                </option>
              ))}
            </select>
          </label>
          <label className="flex flex-1 flex-col gap-2 font-bold">
            {ru ? "Упражнение" : "Çalışma türü"}
            <select
              value={exercise}
              onChange={(e) => setExercise(e.target.value as ListeningExercise)}
              className="min-h-12 rounded-control border border-line bg-surface px-3"
            >
              {[
                ["mixed", ru ? "Смешанное" : "Karışık"],
                ["meaning", ru ? "Понимание смысла" : "Anlamı seç"],
                ["dictation", ru ? "Диктант" : "Duyduğunu yaz"],
                ["gap", ru ? "Пропуски" : "Boşluğu doldur"],
              ].map(([id, name]) => (
                <option key={id} value={id}>
                  {name}
                </option>
              ))}
            </select>
          </label>
        </div>
        <Button onClick={() => void start()} loading={starting} disabled={!q.data?.total_questions}>
          <Headphones className="size-5" aria-hidden />
          {ru ? "Начать практику" : "Dinlemeye başla"}
        </Button>
        {error != null && (
          <Alert tone="danger" live>
            {errorMessage(error, m)}
          </Alert>
        )}
      </Card>
      {q.error ? (
        <ErrorState error={q.error} onRetry={q.reload} />
      ) : !q.data ? (
        <PageLoading />
      ) : (
        <>
          <p className="text-sm text-ink-muted">
            {q.data.units.length} {ru ? "тем" : "ders"} · {q.data.total_questions} {ru ? "упражнений" : "dinleme alıştırması"}
          </p>
          <ul className="flex flex-col gap-3">
            {q.data.units
              .filter((u) => exercise === "mixed" || u[`${exercise}_count` as "meaning_count" | "dictation_count" | "gap_count"] > 0)
              .map((u) => (
                <li key={u.lesson_id}>
                  <Card className="flex flex-col gap-3 sm:flex-row sm:items-center">
                    <div className="flex-1">
                      <p className="font-bold">{u.title}</p>
                      <p className="text-sm text-ink-muted">
                        {levels.find(([id]) => id === u.level)?.[1]} · {u.question_count} {ru ? "упражнений" : "alıştırma"}
                      </p>
                    </div>
                    <div className="flex gap-2">
                      <Button variant="secondary" loading={starting} onClick={() => void start(u.lesson_id)}>
                        {ru ? "Слушать" : "Dinle"}
                      </Button>
                      <ButtonLink href={`/lesson/${u.lesson_id}`} variant="ghost">
                        {ru ? "Урок" : "Dersi aç"}
                      </ButtonLink>
                    </div>
                  </Card>
                </li>
              ))}
          </ul>
        </>
      )}
    </div>
  );
}
