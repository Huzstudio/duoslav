"use client";
import { useState } from "react";
import { Alert, Button, ButtonLink } from "@/components/ui";
import { useSession } from "@/providers/session";
import { useApi } from "@/providers/api";
import { useI18n } from "@/i18n/provider";
import { downloadLesson } from "@/lib/offline";
import type { LessonDetail } from "@/lib/api";
export function OfflineDownload({ lesson }: { lesson: LessonDetail }) {
  const { user } = useSession(),
    api = useApi(),
    { locale } = useI18n(),
    ru = locale === "ru";
  const [busy, setBusy] = useState(false),
    [saved, setSaved] = useState(false),
    [error, setError] = useState(false);
  async function download() {
    if (!user) return;
    setBusy(true);
    setError(false);
    try {
      await downloadLesson(api, user, lesson);
      setSaved(true);
    } catch {
      setError(true);
    } finally {
      setBusy(false);
    }
  }
  return (
    <div className="flex flex-col gap-2">
      <div className="flex flex-wrap gap-2">
        <Button variant="secondary" size="sm" loading={busy} onClick={() => void download()} disabled={!user}>
          {saved ? (ru ? "Скачано" : "İndirildi") : ru ? "Скачать урок" : "Dersi indir"}
        </Button>
        <ButtonLink href="/offline" variant="ghost" size="sm">
          {ru ? "Скачанные уроки" : "İndirilen dersler"}
        </ButtonLink>
      </div>
      <p className="text-xs text-ink-muted">
        {ru
          ? "До 5 уроков на этом устройстве. Ответы проверяются после подключения. Выход из аккаунта удаляет скачанное."
          : "Bu cihazda en fazla 5 ders. Cevaplar bağlantı geldiğinde kontrol edilir. Çıkış yapmak indirmeleri siler."}
      </p>
      {error && (
        <Alert tone="warning">
          {ru
            ? "Не удалось скачать. Проверьте подключение, свободное место и лимит 5 уроков."
            : "İndirilemedi. Bağlantıyı, boş alanı ve 5 ders sınırını kontrol et."}
        </Alert>
      )}
    </div>
  );
}
