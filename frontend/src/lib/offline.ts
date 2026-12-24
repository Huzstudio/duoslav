import type { LessonDetail, LessonSession, Assessment, LessonResult, User, ApiClient } from "./api";
import { newOperationId } from "./api";
export const AUDIO_CACHE = "lingo-course-audio-v1";
export type OfflineAnswer = { questionId: string; answer: string; operationId: string; attempted?: boolean; feedback?: Assessment };
export type OfflinePack = {
  id: string;
  owner: string;
  locale: string;
  title: string;
  lesson: LessonDetail;
  session: LessonSession;
  answers: OfflineAnswer[];
  completeOperation: string;
  result?: LessonResult;
  savedAt: string;
};
const database = () =>
  new Promise<IDBDatabase>((resolve, reject) => {
    const r = indexedDB.open("lingo-offline", 1);
    r.onupgradeneeded = () => r.result.createObjectStore("packages", { keyPath: "id" });
    r.onsuccess = () => resolve(r.result);
    r.onerror = () => reject(r.error);
  });
async function store<T>(mode: IDBTransactionMode, act: (s: IDBObjectStore) => IDBRequest<T>): Promise<T> {
  const db = await database();
  try {
    return await new Promise((resolve, reject) => {
      const tx = db.transaction("packages", mode);
      const r = act(tx.objectStore("packages"));
      tx.oncomplete = () => resolve(r.result);
      tx.onerror = () => reject(tx.error);
      tx.onabort = () => reject(tx.error);
    });
  } finally {
    db.close();
  }
}
export const savePack = (p: OfflinePack) => store("readwrite", (s) => s.put(p));
export const deletePack = (id: string) => store("readwrite", (s) => s.delete(id));
export async function packs(owner: string) {
  return ((await store("readonly", (s) => s.getAll())) as OfflinePack[]).filter((p) => p.owner === owner);
}
export async function clearOffline() {
  try {
    await store("readwrite", (s) => s.clear());
    localStorage.removeItem("lingo.offline.owner");
    await caches.delete(AUDIO_CACHE);
  } catch {
    /* unsupported browser has no persistent packages */
  }
}
export async function downloadLesson(api: ApiClient, user: User, lesson: LessonDetail) {
  if (!("indexedDB" in window) || !("caches" in window) || !("serviceWorker" in navigator)) throw new Error("Offline storage unavailable");
  if (!navigator.serviceWorker.controller) {
    await navigator.serviceWorker.register("/sw.js", { scope: "/" });
  }
  await Promise.race([navigator.serviceWorker.ready, new Promise((_, reject) => setTimeout(() => reject(new Error("Offline setup timed out")), 15000))]);
  const shellResponse = await fetch("/offline");
  if (!shellResponse.ok) throw new Error("Offline shell unavailable");
  const html = await shellResponse.clone().text();
  const assets = [...new Set(html.match(/\/_next\/static\/[^"<>\s\\]+/g) ?? [])];
  const staticCache = await caches.open("lingo-public-static-v1");
  for (const asset of assets) {
    const r = await fetch(asset);
    if (!r.ok) throw new Error("Offline asset download failed");
    await staticCache.put(asset, r);
  }
  await (await caches.open("lingo-offline-shell-v1")).put("/offline", shellResponse);
  const existing = await packs(user.id);
  if (existing.length >= 5 && !existing.some((p) => p.lesson.id === lesson.id)) throw new Error("Download limit: 5 lessons");
  const session = await api.startLesson(lesson.id);
  if (existing.length >= 5 && !existing.some((p) => p.id === session.id)) throw new Error("Download limit: 5 lessons");
  const cache = await caches.open(AUDIO_CACHE);
  const variant = user.preferences.englishVariant;
  const urls = new Set(
    session.questions.flatMap((q) => {
      const a = q.audio;
      const chosen = a?.variants?.[variant];
      return [chosen?.src ?? a?.src, chosen?.slowSrc ?? a?.slowSrc].filter((v): v is string => Boolean(v));
    }),
  );
  for (const url of urls) {
    if (!/^\/api\/v1\/audio\/[a-f0-9]{64}\.mp3$/.test(url)) continue;
    const r = await fetch(url);
    if (!r.ok) throw new Error("Course audio download failed");
    await cache.put(url, r);
  }
  const pack: OfflinePack = {
    id: session.id,
    owner: user.id,
    locale: user.preferences.interfaceLocale,
    title: lesson.title,
    lesson,
    session,
    answers: [],
    completeOperation: newOperationId(),
    savedAt: new Date().toISOString(),
  };
  const previous = existing.find((p) => p.id === pack.id);
  await savePack(previous ?? pack);
  localStorage.setItem("lingo.offline.owner", user.id);
  return pack;
}
export async function syncPack(api: ApiClient, pack: OfflinePack) {
  const user = await api.me();
  if (!user || user.id !== pack.owner) throw new Error("Sign in with the account that downloaded this lesson");
  for (const answer of pack.answers) {
    if (answer.feedback) continue;
    answer.attempted = true;
    await savePack(pack);
    answer.feedback = await api.submitAnswer(pack.session.id, {
      questionId: answer.questionId,
      answer: answer.answer,
      operationId: answer.operationId,
      mode: "lesson",
    });
    await savePack(pack);
  }
  const remaining = pack.session.questions.filter(
    (q) => !pack.session.answeredQuestionIds.includes(q.id) && !pack.answers.some((a) => a.questionId === q.id && a.feedback),
  );
  if (!remaining.length && !pack.result) {
    pack.result = await api.completeSession(pack.session.id, { operationId: pack.completeOperation, mode: "lesson" });
    await savePack(pack);
  }
  return pack;
}
