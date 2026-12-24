"use client";

import { MessageCircle } from "lucide-react";
import { useState } from "react";
import { SpeakButton } from "@/components/media/speak-button";
import { Alert, Button, Card, errorMessage } from "@/components/ui";
import { useI18n } from "@/i18n/provider";
import type { SpeakingFeedback } from "@/lib/api";
import { useQuery } from "@/lib/hooks/use-query";
import { useApi } from "@/providers/api";
import { SpeakingAnswer } from "./speaking-answer";
import { SpeakingFeedbackView } from "./speaking-feedback";

/** After a lesson: answer one of its dialogue questions aloud and get a few pointers. */
export function SpeakingCard({ lessonId }: { lessonId: string }) {
  const { m } = useI18n();
  const api = useApi();
  const q = useQuery(() => api.speakingPrompts(lessonId).catch(() => []), [api, lessonId]);
  const [index, setIndex] = useState(0);
  const [answer, setAnswer] = useState("");
  const [duration, setDuration] = useState<number | undefined>();
  const [feedback, setFeedback] = useState<SpeakingFeedback | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<unknown>(null);
  const prompts = q.data ?? [];
  const prompt = prompts[index];
  if (!prompt) return null;
  const check = async () => {
    setBusy(true);
    setError(null);
    try {
      setFeedback(await api.checkSpeaking({ promptId: prompt.id, transcript: answer, durationMs: duration }));
    } catch (e) {
      setError(e);
    } finally {
      setBusy(false);
    }
  };
  const next = () => {
    setIndex((i) => (i + 1) % prompts.length);
    setAnswer("");
    setDuration(undefined);
    setFeedback(null);
  };
  return (
    <Card className="flex flex-col gap-4">
      <h2 className="flex items-center gap-2 text-lg font-extrabold">
        <MessageCircle className="size-5 text-brand" aria-hidden />
        {m.speaking.title}
      </h2>
      <p className="flex items-center gap-1 text-xl font-bold" lang="en">
        {prompt.question}
        <SpeakButton text={prompt.question} />
      </p>
      <SpeakingAnswer value={answer} onChange={setAnswer} onDuration={setDuration} locked={busy || !!feedback} />
      {feedback && <SpeakingFeedbackView feedback={feedback} />}
      {error != null && (
        <Alert tone="danger" live>
          {errorMessage(error, m)}
        </Alert>
      )}
      <div className="flex flex-wrap gap-2">
        {!feedback && (
          <Button onClick={() => void check()} disabled={!answer.trim()} loading={busy}>
            {m.speaking.check}
          </Button>
        )}
        {prompts.length > 1 && (
          <Button variant="secondary" onClick={next}>
            {m.speaking.another}
          </Button>
        )}
      </div>
    </Card>
  );
}
