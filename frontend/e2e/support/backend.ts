import { createHash, randomUUID } from "node:crypto";
import type { BrowserContext } from "@playwright/test";
import pg from "pg";

/**
 * Test-only access to the DISPOSABLE integration database behind the real Rust backend.
 *
 * Registration/login/Turnstile and synthetic listening scenarios use real UI-created accounts
 * and sessions (auth.spec.ts). Other focused tests use these helpers to create learners and sessions
 * directly in a throwaway database whose name ends in `_test`, exactly like the backend's own
 * integration suite. Nothing here ships in the application bundle; the frontend talks only to
 * the real API. Answer keys are read here solely as the test oracle.
 */
const url = process.env.DUOSLAV_E2E_DATABASE_URL ?? "";

function assertDisposable() {
  const u = new URL(url);
  if (!["127.0.0.1", "localhost", "[::1]"].includes(u.hostname) || !u.pathname.endsWith("_test"))
    throw new Error("DUOSLAV_E2E_DATABASE_URL must point at a loopback database whose name ends in _test");
}

let pool: pg.Pool | null = null;
function db() {
  if (!pool) {
    assertDisposable();
    pool = new pg.Pool({ connectionString: url, max: 2 });
  }
  return pool;
}
export const closeDb = async () => {
  await pool?.end();
  pool = null;
};

const sha256 = (s: string) => createHash("sha256").update(s).digest("hex");
const token = () => randomUUID().replaceAll("-", "") + randomUUID().replaceAll("-", "");

export type Learner = { id: string; email: string };

/** A verified learner without a usable password (the hash is not a valid PHC string). */
export async function createLearner(locale: "tr" | "ru" = "tr", { onboarded = true } = {}): Promise<Learner> {
  const id = randomUUID();
  const email = `e2e-${id}@example.test`;
  await db().query("INSERT INTO users(id,email,password_hash,locale,email_verified,onboarded) VALUES($1,$2,'!e2e-no-password',$3,true,$4)", [
    id,
    email,
    locale,
    onboarded,
  ]);
  return { id, email };
}

/** Creates a backend session row and returns its cookie value (one per simulated device). */
export async function createSession(userId: string): Promise<string> {
  const value = token();
  await db().query("INSERT INTO auth_sessions VALUES($1,$2,$3,now()+interval '1 day')", [sha256(value), userId, token()]);
  return value;
}

export async function expireSessions(userId: string) {
  await db().query("UPDATE auth_sessions SET expires_at=now()-interval '1 second' WHERE user_id=$1", [userId]);
}

/** Signs a browser context in as the learner with a fresh backend session cookie. */
export async function signIn(context: BrowserContext, baseURL: string, learner: Learner) {
  const cookie = await createSession(learner.id);
  await context.addCookies([{ name: "lingo_session", value: cookie, url: `${baseURL}/api/v1/`, httpOnly: true, sameSite: "Lax" }]);
  return cookie;
}

export type KeyedQuestion = { id: string; type: string; availability: string; answers: string[]; options: string[]; words: string[] };

/** Current answer key for a lesson (test oracle only; never exposed to the browser). */
export async function answerKey(lessonId: string, locale: "tr" | "ru" = "tr"): Promise<KeyedQuestion[]> {
  const { rows } = await db().query("SELECT v.payload FROM lesson_versions v JOIN current_lessons c USING (lesson_id, content_version) WHERE lesson_id=$1", [
    lessonId,
  ]);
  type Raw = { a?: string | string[]; o?: string[] };
  const qs = (rows[0]?.payload?.questions ?? []) as (KeyedQuestion & { ru?: { raw?: Raw } })[];
  return qs.map(({ ru, ...q }) => {
    const raw = locale === "ru" ? ru?.raw : undefined;
    if (!raw) return q;
    return { ...q, answers: raw.a === undefined ? q.answers : [raw.a].flat(), options: raw.o ?? q.options };
  });
}

export async function answerCount(userId: string) {
  const { rows } = await db().query("SELECT count(*)::int AS n FROM answers a JOIN lesson_sessions s ON s.id=a.session_id WHERE s.user_id=$1", [userId]);
  return rows[0].n as number;
}

/** Issues an account-email token the way the backend does (hashed, 30 minutes, single use). */
export async function issueAccountToken(userId: string, purpose: "verify" | "reset", { expired = false } = {}) {
  const value = token();
  await db().query("INSERT INTO account_tokens VALUES($1,$2,$3,now()+$4::interval,NULL)", [
    sha256(value),
    userId,
    purpose,
    expired ? "-1 minute" : "30 minutes",
  ]);
  return value;
}

export async function accountState(userId: string) {
  const { rows } = await db().query(
    "SELECT email_verified, password_hash, (SELECT count(*)::int FROM auth_sessions WHERE user_id=$1) AS sessions FROM users WHERE id=$1",
    [userId],
  );
  return rows[0] as { email_verified: boolean; password_hash: string; sessions: number };
}

export async function setEmailVerified(userId: string, verified: boolean) {
  await db().query("UPDATE users SET email_verified=$2 WHERE id=$1", [userId, verified]);
}

export async function setRole(userId: string, role: "learner" | "editor" | "admin") {
  await db().query("UPDATE users SET role=$2 WHERE id=$1", [userId, role]);
}

export async function userRow(userId: string) {
  const { rows } = await db().query("SELECT display_name, onboarded, start_point, placement_result, deleting_at FROM users WHERE id=$1", [userId]);
  return rows[0] as { display_name: string | null; onboarded: boolean; start_point: string; placement_result: unknown; deleting_at: Date | null } | undefined;
}

/** Makes every scheduled review of the learner due now (time travel for the review queue). */
export async function makeReviewsDue(userId: string) {
  const { rowCount } = await db().query("UPDATE reviews SET due_at=now()-interval '1 minute' WHERE user_id=$1", [userId]);
  return rowCount ?? 0;
}

export async function reportsOf(userId: string) {
  const { rows } = await db().query("SELECT kind, status, resolution, question_id, content_version FROM content_reports WHERE user_id=$1", [userId]);
  return rows as { kind: string; status: string; resolution: string | null; question_id: string | null; content_version: string }[];
}

export async function sessionCount(userId: string) {
  const { rows } = await db().query("SELECT count(*)::int AS n FROM auth_sessions WHERE user_id=$1", [userId]);
  return rows[0].n as number;
}
