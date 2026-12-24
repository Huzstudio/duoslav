/**
 * Local persistence for operations that must survive reloads and connection loss.
 * Each entry keeps its operation id so a retry is recognised by the backend as the
 * same request (idempotency), and keeps the learner's typed text so nothing is lost.
 */
export type PendingAnswer = { questionId: string; answer: string; operationId: string; skip?: "cannot_listen" };

const key = (sessionId: string, kind: "answer" | "complete") => `lingo.pending.${kind}.${sessionId}`;

function read<T>(k: string): T | null {
  try {
    const raw = localStorage.getItem(k);
    return raw ? (JSON.parse(raw) as T) : null;
  } catch {
    return null;
  }
}
function write(k: string, v: unknown) {
  try {
    if (v === null) localStorage.removeItem(k);
    else localStorage.setItem(k, JSON.stringify(v));
  } catch {
    // Storage may be unavailable (private mode); the in-memory copy still works.
  }
}

export const pendingAnswer = {
  get: (sessionId: string) => read<PendingAnswer>(key(sessionId, "answer")),
  set: (sessionId: string, v: PendingAnswer | null) => write(key(sessionId, "answer"), v),
};

export const pendingCompletion = {
  get: (sessionId: string) => read<{ operationId: string }>(key(sessionId, "complete"))?.operationId ?? null,
  set: (sessionId: string, operationId: string | null) => write(key(sessionId, "complete"), operationId ? { operationId } : null),
};
