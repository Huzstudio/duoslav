"use client";

import { Mic, MicOff, Play, RotateCcw, Square } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { Alert, Button, Spinner } from "@/components/ui";
import { useI18n } from "@/i18n/provider";
import { useApi } from "@/providers/api";
import { newOperationId } from "@/lib/api";
import type { components } from "@/lib/api/schema";

type MicState = "idle" | "requesting" | "denied" | "unsupported" | "recording" | "processing" | "ready";

/**
 * Explicit local transcription and ordered word comparison; no pronunciation score.
 */
export function MicPractice({
  sentence,
  onSkip,
  onTranscript,
  onDuration,
  transcriptOnly = false,
  disabled = false,
}: {
  sentence: string;
  onSkip?: () => void;
  onTranscript?: (text: string) => void;
  onDuration?: (ms: number) => void;
  transcriptOnly?: boolean;
  disabled?: boolean;
}) {
  const { m, locale } = useI18n();
  const api = useApi();
  const ru = locale === "ru";
  const blobRef = useRef<Blob | null>(null);
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);
  const cancelled = useRef(false);
  const [checking, setChecking] = useState(false);
  const [result, setResult] = useState<components["schemas"]["SpeechResult"] | null>(null);
  const [checkError, setCheckError] = useState(false);
  const [state, setState] = useState<MicState>("idle");
  const [url, setUrl] = useState<string | null>(null);
  const recorder = useRef<MediaRecorder | null>(null);
  const startedAt = useRef(0);
  const chunks = useRef<Blob[]>([]);
  const stream = useRef<MediaStream | null>(null);

  useEffect(
    () => () => {
      cancelled.current = true;
      if (timer.current) clearTimeout(timer.current);
      if (recorder.current) {
        recorder.current.onstop = null;
        if (recorder.current.state !== "inactive") recorder.current.stop();
      }
      stream.current?.getTracks().forEach((t) => t.stop());
    },
    [],
  );
  useEffect(() => () => void (url && URL.revokeObjectURL(url)), [url]);

  const start = async () => {
    if (typeof window === "undefined" || !navigator.mediaDevices?.getUserMedia || typeof MediaRecorder === "undefined") {
      setState("unsupported");
      return;
    }
    cancelled.current = false;
    setResult(null);
    setCheckError(false);
    setState("requesting");
    try {
      stream.current = await navigator.mediaDevices.getUserMedia({ audio: true });
    } catch {
      setState("denied");
      return;
    }
    if (cancelled.current) {
      stream.current?.getTracks().forEach((t) => t.stop());
      return;
    }
    chunks.current = [];
    const r = new MediaRecorder(stream.current);
    r.ondataavailable = (e) => e.data.size && chunks.current.push(e.data);
    r.onstop = () => {
      if (cancelled.current) {
        stream.current?.getTracks().forEach((t) => t.stop());
        return;
      }
      stream.current?.getTracks().forEach((t) => t.stop());
      if (timer.current) clearTimeout(timer.current);
      const blob = new Blob(chunks.current, { type: r.mimeType });
      blobRef.current = blob;
      onDuration?.(Math.round(performance.now() - startedAt.current));
      setUrl(URL.createObjectURL(blob));
      setState("ready");
    };
    recorder.current = r;
    startedAt.current = performance.now();
    r.start();
    timer.current = setTimeout(() => {
      if (r.state === "recording") {
        setState("processing");
        r.stop();
      }
    }, 30_000);
    setState("recording");
  };
  const stop = () => {
    setState("processing");
    recorder.current?.stop();
  };

  const check = async () => {
    const blob = blobRef.current;
    if (!blob || blob.size > 3 * 1024 * 1024) {
      setCheckError(true);
      return;
    }
    setChecking(true);
    setCheckError(false);
    setResult(null);
    try {
      const bytes = new Uint8Array(await blob.arrayBuffer());
      let binary = "";
      for (let i = 0; i < bytes.length; i += 8192) binary += String.fromCharCode(...bytes.subarray(i, i + 8192));
      const { id } = await api.startSpeech({
        operation_id: newOperationId(),
        target: sentence.slice(0, 600) || "Free response",
        content_type: blob.type,
        audio_base64: btoa(binary),
      });
      for (let i = 0; i < 90 && !cancelled.current; i++) {
        const job = await api.speechJob(id);
        if (job.status === "completed" && job.result) {
          setResult(job.result);
          onTranscript?.(job.result.transcript);
          return;
        }
        if (job.status === "failed") throw new Error("speech_processing_failed");
        await new Promise((resolve) => setTimeout(resolve, 2000));
      }
      if (!cancelled.current) throw new Error("speech_processing_timeout");
    } catch {
      if (!cancelled.current) setCheckError(true);
    } finally {
      if (!cancelled.current) setChecking(false);
    }
  };

  return (
    <div className="flex flex-col gap-3 rounded-card border border-line bg-surface-muted p-4">
      <p className="text-sm font-bold text-ink-subtle">{m.mic.title}</p>
      <p lang="en" className="text-lg font-semibold">
        {sentence}
      </p>
      <p className="text-sm text-ink-muted" aria-live="polite">
        {
          {
            idle: m.mic.idle,
            requesting: m.mic.requesting,
            denied: "",
            unsupported: "",
            recording: m.mic.recording,
            processing: m.mic.processing,
            ready: m.mic.ready,
          }[state]
        }
      </p>
      {state === "denied" && <Alert tone="warning">{m.mic.denied}</Alert>}
      {state === "unsupported" && <Alert tone="warning">{m.mic.unsupported}</Alert>}
      <div className="flex flex-wrap items-center gap-2">
        {(state === "idle" || state === "denied" || state === "unsupported") && (
          <Button variant="secondary" onClick={start} disabled={disabled || state === "unsupported"}>
            <Mic className="size-5" aria-hidden /> {m.mic.start}
          </Button>
        )}
        {state === "requesting" && <Spinner className="size-6 text-accent" label={m.mic.requesting} />}
        {state === "recording" && (
          <Button variant="danger" onClick={stop}>
            <span className="size-2.5 animate-pulse rounded-full bg-current" aria-hidden />
            <Square className="size-4" aria-hidden /> {m.mic.stop}
          </Button>
        )}
        {state === "processing" && <Spinner className="size-6 text-accent" label={m.mic.processing} />}
        {state === "ready" && url && (
          <>
            <Button variant="secondary" onClick={() => void new Audio(url).play()}>
              <Play className="size-5" aria-hidden /> {m.mic.playback}
            </Button>
            <Button variant="secondary" onClick={() => void check()} loading={checking} disabled={disabled}>
              {ru ? "Проверить запись" : "Kaydı kontrol et"}
            </Button>
            <Button variant="ghost" onClick={start} disabled={disabled || checking}>
              <RotateCcw className="size-5" aria-hidden /> {m.mic.again}
            </Button>
          </>
        )}
        {onSkip && (
          <Button variant="ghost" size="sm" onClick={onSkip}>
            <MicOff className="size-4" aria-hidden /> {m.mic.skip}
          </Button>
        )}
      </div>
      <p className="text-xs text-ink-subtle">
        {ru
          ? "Запись до 30 секунд. При проверке запись временно отправляется на сервер и удаляется после обработки локальной моделью. Это проверка распознанных слов, а не оценка произношения."
          : "En fazla 30 saniye. Kontrol ettiğinde kayıt geçici olarak sunucuya gönderilir ve yerel modelle işlendikten sonra silinir. Tanınan kelimeler karşılaştırılır; telaffuz puanı verilmez."}
      </p>
      {checkError && (
        <Alert tone="warning">
          {ru
            ? "Не удалось обработать запись. Попробуйте снова или используйте текстовый ответ."
            : "Kayıt işlenemedi. Tekrar deneyebilir veya metinle cevap verebilirsin."}
        </Alert>
      )}
      {result && (
        <div className="flex flex-col gap-2" role="status">
          <p className="font-bold">{ru ? "Распознанный текст" : "Tanınan metin"}</p>
          <p lang="en">{result.transcript}</p>
          {!transcriptOnly && (
            <>
              <p>
                {ru ? "Пропущенные слова" : "Eksik kelimeler"}: <span lang="en">{result.missing_words.join(", ") || "—"}</span>
              </p>
              <p>
                {ru ? "Другие слова" : "Farklı kelimeler"}: <span lang="en">{result.extra_words.join(", ") || "—"}</span>
              </p>
            </>
          )}
        </div>
      )}
    </div>
  );
}
