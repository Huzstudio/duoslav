/**
 * DEVELOPMENT FIXTURES ONLY.
 *
 * An in-browser stand-in for the Rust API so interface work can proceed before
 * contracts/openapi.yaml exists. Data comes from src/dev/fixtures/content.json
 * (generated from read-only legacy sources); state lives in localStorage under
 * a clearly separate key. This module is excluded from production builds by the
 * FIXTURE_MODE guard in src/lib/api/index.ts. Nothing here is real progress,
 * real assessment or real authentication.
 */
import type { ApiClient } from "@/lib/api/client";
import { ApiError } from "@/lib/api/errors";
import type {
  Assessment,
  ContentReport,
  Dashboard,
  LearningPath,
  LessonDetail,
  LessonResult,
  LessonSession,
  LessonStatus,
  Locale,
  PathLesson,
  Preferences,
  ProgressOverview,
  Question,
  QuestionType,
  UnitKind,
  User,
  VocabularyItem,
} from "@/lib/api/types";
import { assess, type AnswerKey } from "./assess";
import content from "./fixtures/content.json";

type L10n = { tr: string; ru: string | null };
type StoredQuestion = { t: QuestionType; p?: string; a: string; o?: string[]; w?: string[]; e: string };
type StoredUnit = {
  slug: string;
  kind: UnitKind;
  title: string;
  recall: string;
  rule?: string;
  use?: string;
  form?: string;
  tip?: string;
  covers?: string;
  text?: string;
  ex?: { en: string; tr: string }[];
  real?: string[];
  mistakes?: { wrong: string; right: string; why: string }[];
  vocab?: { word: string; meaning: string; example?: string; colloc?: string; note?: string }[];
  q: StoredQuestion[];
};
type FixtureUnit = {
  id: number;
  legacyId: string;
  kind: UnitKind;
  level: string;
  title: L10n;
  recall: L10n;
  questionCount: number;
  content?: { tr: StoredUnit | null; ru: StoredUnit | null };
};
type Bundle = {
  levels: { id: string; cefr: string; title: L10n; description: L10n }[];
  modules: { id: string; level: string; title: L10n; units: number[] }[];
  order: number[];
  units: Record<string, FixtureUnit>;
};
const data = content as unknown as Bundle;

type StoredSession = {
  id: string;
  lessonId: string | null;
  mode: LessonSession["mode"];
  status: "active" | "completed";
  questionIds: string[];
  answers: Assessment[];
};
type State = {
  user: (User & { password: string }) | null;
  pendingVerification: string | null;
  completed: Record<string, number>;
  xp: { date: string; amount: number }[];
  sessions: Record<string, StoredSession>;
  operations: Record<string, unknown>;
  mistakes: Record<string, { at: string }>;
  reports: ContentReport[];
  placementStart: number | null;
};

const STORAGE_KEY = "lingo.dev-fixtures.v1";
const SIGNED_OUT = `${STORAGE_KEY}.signedOut`;
const empty = (): State => ({
  user: null,
  pendingVerification: null,
  completed: {},
  xp: [],
  sessions: {},
  operations: {},
  mistakes: {},
  reports: [],
  placementStart: null,
});
function load(): State {
  if (typeof localStorage === "undefined") return empty();
  try {
    return { ...empty(), ...JSON.parse(localStorage.getItem(STORAGE_KEY) ?? "{}") };
  } catch {
    return empty();
  }
}
function save(s: State) {
  localStorage.setItem(STORAGE_KEY, JSON.stringify(s));
}
const delay = (ms = 180) => new Promise((r) => setTimeout(r, ms));
const today = (tz?: string) => new Intl.DateTimeFormat("en-CA", { timeZone: tz }).format(new Date());
const uid = () => crypto.randomUUID();

const PASS = 0.8;
const PLACEMENT_SIZE = 12;

export function createFixtureClient(getLocale: () => string): ApiClient {
  const locale = (): Locale => (getLocale() === "ru" ? "ru" : "tr");
  const pick = (v: L10n) => (locale() === "ru" && v.ru ? v.ru : v.tr);
  const missing = (v: L10n) => locale() === "ru" && !v.ru;
  const requireUser = (s: State) => {
    if (!s.user) throw new ApiError("unauthorized", "Not signed in", 401);
    return s.user;
  };
  const unitContent = (u: FixtureUnit) => {
    const c = u.content;
    if (!c?.tr) return null;
    const ru = locale() === "ru" ? c.ru : null;
    return { unit: ru ?? c.tr, missing: locale() === "ru" && !ru };
  };
  const unit = (id: string | number) => data.units[String(id)];

  function statusOf(s: State, id: number): LessonStatus {
    if (String(id) in s.completed) return "completed";
    const active = Object.values(s.sessions).some((x) => x.lessonId === String(id) && x.status === "active");
    if (active) return "in_progress";
    const idx = data.order.indexOf(id);
    const start = s.placementStart ?? data.order[0]!;
    if (idx <= data.order.indexOf(start)) return "available";
    const prev = data.order[idx - 1]!;
    return String(prev) in s.completed && unit(id)?.content ? "available" : "locked";
  }
  function pathLesson(s: State, u: FixtureUnit): PathLesson {
    return {
      id: String(u.id),
      legacyId: u.id,
      kind: u.kind,
      title: pick(u.title),
      recall: pick(u.recall),
      questionCount: u.questionCount,
      status: statusOf(s, u.id),
      bestAccuracy: s.completed[String(u.id)] ?? null,
      translationMissing: missing(u.title),
    };
  }
  function questionFor(id: string): { q: Question; key: AnswerKey } {
    const [unitId, idx] = id.split("-");
    const u = unit(unitId!);
    const c = u && unitContent(u);
    const raw = c?.unit.q[Number(idx)];
    if (!raw) throw new ApiError("not_found", `Question ${id} not in fixtures`, 404);
    const tokens =
      raw.t === "order"
        ? [
            ...(raw.w ??
              raw.a
                .split(" / ")[0]!
                .replace(/[.?!]$/, "")
                .split(" ")),
          ].sort(() => Math.random() - 0.5)
        : null;
    const options = raw.o ? [...raw.o].sort(() => Math.random() - 0.5) : null;
    return {
      q: {
        id,
        type: raw.t,
        prompt: raw.p ?? "",
        options,
        tokens,
        audio: raw.t === "dict" ? { src: null, slowSrc: null, speechText: raw.a.split(" / ")[0] } : null,
        availability: "ready",
      },
      key: { type: raw.t, answer: raw.a, options: raw.o ?? null, explanation: raw.e },
    };
  }
  function toSession(s: StoredSession): LessonSession {
    return {
      id: s.id,
      lessonId: s.lessonId,
      mode: s.mode,
      status: s.status,
      contentVersion: "fixture",
      questions: s.questionIds.map((id) => questionFor(id).q),
      answeredQuestionIds: s.answers.map((a) => a.questionId),
      answers: s.answers,
    };
  }
  function streak(s: State) {
    const tz = s.user?.preferences.timezone;
    const days = new Set(s.xp.map((x) => x.date));
    let current = 0;
    const d = new Date();
    if (!days.has(today(tz))) d.setDate(d.getDate() - 1);
    while (days.has(new Intl.DateTimeFormat("en-CA", { timeZone: tz }).format(d))) {
      current++;
      d.setDate(d.getDate() - 1);
    }
    return { current, longest: Math.max(current, Number(localStorage.getItem(`${STORAGE_KEY}.longest`) ?? 0)), activeToday: days.has(today(tz)) };
  }
  function dailyGoal(s: State) {
    const date = today(s.user?.preferences.timezone);
    return { date, targetXp: s.user?.preferences.dailyGoalXp ?? 20, earnedXp: s.xp.filter((x) => x.date === date).reduce((n, x) => n + x.amount, 0) };
  }
  function idempotent<T>(s: State, op: string, run: () => T): T {
    if (op in s.operations) return s.operations[op] as T;
    const result = run();
    s.operations[op] = result;
    return result;
  }
  function newSession(s: State, mode: StoredSession["mode"], lessonId: string | null, questionIds: string[]) {
    const session: StoredSession = { id: uid(), lessonId, mode, status: "active", questionIds, answers: [] };
    s.sessions[session.id] = session;
    save(s);
    return toSession(session);
  }
  const defaults = (loc: Locale, timezone: string): Preferences => ({
    interfaceLocale: loc,
    englishVariant: "us",
    goal: null,
    dailyGoalXp: 20,
    studyMinutes: 10,
    timezone,
    theme: "system",
    soundEffects: true,
    reduceMotion: false,
    reminders: false,
    slowAudio: false,
  });
  const publicUser = (u: State["user"]): User => {
    const { password: _password, ...rest } = u!;
    void _password;
    return rest;
  };

  return {
    mode: "fixtures",
    // Fixture mode exposes screens the contract does not cover yet so they can be designed;
    // they are labelled development-only and are hidden in real-API mode.
    capabilities: {
      placement: true,
      reviewSessions: true,
      vocabulary: true,
      reports: true,
      admin: true,
      // Fixtures carry no versioned source records; corrections are only exercised against the real API.
      contentCorrections: false,
      roles: true,
      skipListening: true,
      accountDeletion: true,
      // The adaptive engine runs only on the real backend; fixture screens fall back to the lesson path.
      adaptive: false,
      passwordMinLength: 12,
    },
    async me() {
      await delay(60);
      const s = load();
      if (sessionStorage.getItem(SIGNED_OUT)) return null;
      return s.user ? publicUser(s.user) : null;
    },
    async register(i) {
      await delay();
      const s = load();
      if (i.password.length < 12) throw new ApiError("validation", "Password too short", 422, null, { password: "too_short" });
      s.user = {
        id: uid(),
        email: i.email,
        displayName: null,
        emailVerified: true,
        roles: ["learner", "admin"],
        onboarded: false,
        createdAt: new Date().toISOString(),
        preferences: defaults(i.locale, i.timezone),
        password: i.password,
      };
      s.pendingVerification = i.email;
      sessionStorage.removeItem(SIGNED_OUT);
      save(s);
      return { verificationRequired: false };
    },
    async login(i) {
      await delay();
      const s = load();
      if (!s.user || s.user.email !== i.email || s.user.password !== i.password) throw new ApiError("unauthorized", "Invalid email or password", 401);
      sessionStorage.removeItem(SIGNED_OUT);
      return publicUser(s.user);
    },
    async logout() {
      await delay(60);
      // Keeps the fixture account so sign-in can be retried; only the "session" ends.
      sessionStorage.setItem(SIGNED_OUT, "1");
    },
    async requestPasswordReset() {
      await delay();
    },
    async resetPassword() {
      await delay();
      throw new ApiError("not_configured", "Password reset requires the real backend and Resend", 501);
    },
    async verifyEmail() {
      await delay();
      throw new ApiError("not_configured", "Email verification requires the real backend and Resend", 501);
    },
    async resendVerification() {
      await delay();
    },
    async completeOnboarding(i) {
      await delay();
      const s = load();
      const u = requireUser(s);
      u.onboarded = true;
      u.preferences = { ...u.preferences, goal: i.goal, studyMinutes: i.studyMinutes, dailyGoalXp: i.dailyGoalXp, englishVariant: i.englishVariant };
      save(s);
      return publicUser(u);
    },
    async updatePreferences(patch) {
      await delay(80);
      const s = load();
      const u = requireUser(s);
      u.preferences = { ...u.preferences, ...patch };
      save(s);
      return publicUser(u);
    },
    async updateProfile(patch) {
      await delay(80);
      const s = load();
      const u = requireUser(s);
      u.displayName = patch.displayName;
      save(s);
      return publicUser(u);
    },
    async deleteAccount(i) {
      await delay();
      const s = load();
      if (requireUser(s).password !== i.password) throw new ApiError("unauthorized", "Wrong password", 401);
      save(empty());
      sessionStorage.setItem(SIGNED_OUT, "1");
      return { cleanupPending: false };
    },
    async dashboard(): Promise<Dashboard> {
      await delay();
      const s = load();
      requireUser(s);
      const next = data.order.map((id) => unit(id)!).find((u) => ["available", "in_progress"].includes(statusOf(s, u.id)));
      const resume = Object.values(s.sessions).find((x) => x.status === "active" && x.mode === "lesson");
      const mod = next && data.modules.find((m) => m.units.includes(next.id));
      const lvl = next && data.levels.find((l) => l.id === next.level);
      return {
        level: lvl ? { cefr: lvl.cefr, title: pick(lvl.title) } : null,
        totalXp: s.xp.reduce((n, x) => n + x.amount, 0),
        streak: streak(s),
        dailyGoal: dailyGoal(s),
        dueReviews: Object.keys(s.mistakes).length,
        nextLesson: next && mod && lvl ? { ...pathLesson(s, next), moduleTitle: pick(mod.title), levelCefr: lvl.cefr } : null,
        resume: resume
          ? {
              sessionId: resume.id,
              lessonId: resume.lessonId!,
              lessonTitle: pick(unit(resume.lessonId!)!.title),
              answered: resume.answers.length,
              total: resume.questionIds.length,
            }
          : null,
      };
    },
    async learningPath(): Promise<LearningPath> {
      await delay();
      const s = load();
      const levels = data.levels.map((l) => ({
        id: l.id,
        cefr: l.cefr,
        title: pick(l.title),
        description: pick(l.description),
        contentAvailable: true,
        modules: data.modules
          .filter((m) => m.level === l.id)
          .map((m) => ({ id: m.id, title: pick(m.title), translationMissing: missing(m.title), lessons: m.units.map((id) => pathLesson(s, unit(id)!)) })),
      }));
      // C2 is a documented target with no source content; shown, never as available.
      levels.push({ id: "C2", cefr: "C2", title: "C2", description: "", contentAvailable: false, modules: [] });
      return { levels };
    },
    async lesson(id): Promise<LessonDetail> {
      await delay();
      const u = unit(id);
      const c = u && unitContent(u);
      if (!u || !c) throw new ApiError("not_found", "Lesson content is not included in the development fixtures", 404);
      const x = c.unit;
      return {
        id: String(u.id),
        contentVersion: "fixture",
        kind: u.kind,
        levelCefr: data.levels.find((l) => l.id === u.level)?.cefr ?? "",
        title: x.title,
        recall: x.recall,
        questionCount: x.q.length,
        contentLocale: c.missing ? "tr" : locale(),
        translationMissing: c.missing,
        explanation: {
          rule: x.rule,
          use: x.use,
          form: x.form ? x.form.split("\n") : [],
          tip: x.tip,
          covers: x.covers,
          text: x.text ? x.text.split("\n") : [],
          examples: (x.ex ?? []).map((e) => ({ en: e.en, translation: e.tr })),
          dialogue: x.real ?? [],
          mistakes: x.mistakes ?? [],
          vocabulary: (x.vocab ?? []).map((v) => ({ word: v.word, meaning: v.meaning, example: v.example, collocations: v.colloc, note: v.note })),
        },
        unavailableCount: 0,
        unavailable: [],
      };
    },
    async startLesson(lessonId) {
      await delay();
      const s = load();
      requireUser(s);
      const active = Object.values(s.sessions).find((x) => x.lessonId === lessonId && x.status === "active" && x.mode === "lesson");
      if (active) return toSession(active);
      if (statusOf(s, Number(lessonId)) === "locked") throw new ApiError("forbidden", "Lesson is locked", 403);
      const u = unit(lessonId);
      const c = u && unitContent(u);
      if (!c) throw new ApiError("not_found", "Lesson content is not included in the development fixtures", 404);
      return newSession(
        s,
        "lesson",
        lessonId,
        c.unit.q.map((_, i) => `${lessonId}-${i}`),
      );
    },
    async startReview() {
      await delay();
      const s = load();
      requireUser(s);
      let ids = Object.keys(s.mistakes).slice(0, 10);
      if (!ids.length) {
        ids = Object.keys(s.completed)
          .flatMap((id) => (unitContent(unit(id)!)?.unit.q ?? []).map((q, i) => ({ id: `${id}-${i}`, t: q.t })))
          .filter((q) => q.t !== "write")
          .sort(() => Math.random() - 0.5)
          .slice(0, 8)
          .map((q) => q.id);
      }
      if (!ids.length) throw new ApiError("not_found", "Nothing to review yet", 404);
      return newSession(s, "review", null, ids);
    },
    async startPlacement() {
      await delay();
      const s = load();
      requireUser(s);
      const pool = Object.values(data.units)
        .filter((u) => u.content?.tr && u.kind !== "checkpoint")
        .flatMap((u) => u.content!.tr!.q.map((q, i) => ({ id: `${u.id}-${i}`, t: q.t })))
        .filter((q) => q.t === "mc" || q.t === "fill" || q.t === "meaning");
      const ids = pool
        .sort(() => Math.random() - 0.5)
        .slice(0, PLACEMENT_SIZE)
        .map((q) => q.id);
      return newSession(s, "placement", null, ids);
    },
    // Vocabulary practice is only exercised against the real API.
    startVocabularyPractice: () => notInFixtures(),
    async session(id) {
      await delay(80);
      const s = load();
      const x = s.sessions[id];
      if (!x) throw new ApiError("not_found", "Session not found", 404);
      return toSession(x);
    },
    async submitAnswer(sessionId, i) {
      await delay(220);
      const s = load();
      const x = s.sessions[sessionId];
      if (!x || x.status !== "active") throw new ApiError("conflict", "Session is not active", 409);
      const result = idempotent(s, i.operationId, () => {
        const existing = x.answers.find((a) => a.questionId === i.questionId);
        if (existing) return existing;
        const { key } = questionFor(i.questionId);
        const a: Assessment = i.skip
          ? { questionId: i.questionId, verdict: "skipped", submitted: "", canonical: null, acceptedAnswers: [], explanation: null, guidance: [] }
          : assess(i.questionId, key, i.answer);
        x.answers.push(a);
        if (a.verdict === "incorrect") s.mistakes[i.questionId] = { at: new Date().toISOString() };
        else if (a.verdict === "correct" || a.verdict === "accepted_with_guidance") delete s.mistakes[i.questionId];
        return a;
      });
      save(s);
      return result;
    },
    async completeSession(sessionId, i) {
      await delay(260);
      const s = load();
      const x = s.sessions[sessionId];
      if (!x) throw new ApiError("not_found", "Session not found", 404);
      const result = idempotent(s, i.operationId, (): LessonResult => {
        if (x.answers.length < x.questionIds.length) throw new ApiError("conflict", "Not all questions answered", 409);
        const scored = x.answers.filter((a) => a.verdict !== "self_review" && a.verdict !== "skipped");
        const correct = scored.filter((a) => a.verdict === "correct" || a.verdict === "accepted_with_guidance").length;
        const accuracy = scored.length ? correct / scored.length : 1;
        const passed = accuracy >= PASS;
        const hadActivity = streak(s).activeToday;
        const xpEarned = x.status === "completed" ? 0 : correct + (passed ? 5 : 0);
        x.status = "completed";
        if (xpEarned) s.xp.push({ date: today(s.user?.preferences.timezone), amount: xpEarned });
        let next: LessonResult["next"] = null;
        let placement: LessonResult["placement"] = null;
        if (x.mode === "lesson" && x.lessonId) {
          if (passed) s.completed[x.lessonId] = Math.max(s.completed[x.lessonId] ?? 0, accuracy);
          const n = data.order[data.order.indexOf(Number(x.lessonId)) + 1];
          if (n !== undefined && passed) next = { lessonId: String(n), title: pick(unit(n)!.title) };
        }
        if (x.mode === "placement") {
          // Development heuristic only; real placement rules belong to the backend.
          const a1 = data.modules.find((m) => m.level === "L0")!.units[0]!;
          const start = accuracy >= 0.7 ? a1 : data.order[0]!;
          s.placementStart = start;
          placement = { cefr: accuracy >= 0.7 ? "A1" : "Pre-A1", startLessonId: String(start) };
          next = { lessonId: String(start), title: pick(unit(start)!.title) };
        }
        const st = streak(s);
        localStorage.setItem(`${STORAGE_KEY}.longest`, String(st.longest));
        return {
          sessionId,
          lessonId: x.lessonId,
          mode: x.mode,
          correct,
          total: scored.length,
          accuracy,
          passed,
          xpEarned,
          streak: { ...st, extendedToday: !hadActivity && st.activeToday },
          dailyGoal: dailyGoal(s),
          mistakes: x.answers
            .filter((a) => a.verdict === "incorrect")
            .map((a) => ({
              questionId: a.questionId,
              prompt: questionFor(a.questionId).q.prompt,
              submitted: a.submitted,
              canonical: a.canonical,
              explanation: a.explanation,
            })),
          next,
          placement,
        };
      });
      save(s);
      return result;
    },
    async abandonSession(sessionId) {
      await delay(60);
      const s = load();
      delete s.sessions[sessionId];
      save(s);
    },
    async vocabulary(q) {
      await delay();
      const s = load();
      const items: VocabularyItem[] = [];
      for (const id of data.order) {
        const u = unit(id)!;
        const c = unitContent(u);
        if (!c) continue;
        const done = String(id) in s.completed;
        (c.unit.vocab ?? []).forEach((v, i) =>
          items.push({
            id: `${id}-v${i}`,
            word: v.word,
            meaning: v.meaning,
            example: v.example,
            collocations: v.colloc,
            note: v.note,
            lessonId: String(id),
            lessonTitle: c.unit.title,
            levelCefr: data.levels.find((l) => l.id === u.level)?.cefr ?? "",
            strength: done ? Math.round((s.completed[String(id)] ?? 0) * 4) / 4 : 0,
            due: done && (s.completed[String(id)] ?? 0) < 1,
          }),
        );
      }
      const term = q.search.trim().toLowerCase();
      const filtered = items.filter((v) => (!term || `${v.word} ${v.meaning}`.toLowerCase().includes(term)) && (!q.dueOnly || v.due));
      return { items: filtered, total: filtered.length };
    },
    async reviewSummary() {
      await delay();
      const s = load();
      const items = Object.entries(s.mistakes).map(([id, m]) => ({
        questionId: id,
        prompt: questionFor(id).q.prompt,
        lessonTitle: pick(unit(id.split("-")[0]!)!.title),
        lastAnsweredAt: m.at,
      }));
      return { dueCount: items.length, mistakeCount: items.length, items };
    },
    async progress(): Promise<ProgressOverview> {
      await delay();
      const s = load();
      const answers = Object.values(s.sessions)
        .flatMap((x) => x.answers)
        .filter((a) => a.verdict !== "self_review" && a.verdict !== "skipped");
      const good = answers.filter((a) => a.verdict === "correct" || a.verdict === "accepted_with_guidance").length;
      const tz = s.user?.preferences.timezone;
      const activity = Array.from({ length: 28 }, (_, i) => {
        const d = new Date();
        d.setDate(d.getDate() - (27 - i));
        const date = new Intl.DateTimeFormat("en-CA", { timeZone: tz }).format(d);
        return { date, xp: s.xp.filter((x) => x.date === date).reduce((n, x) => n + x.amount, 0) };
      });
      const vocab = await this.vocabulary({ search: "", dueOnly: false });
      return {
        totalXp: s.xp.reduce((n, x) => n + x.amount, 0),
        lessonsCompleted: Object.keys(s.completed).length,
        questionsAnswered: answers.length,
        accuracy: answers.length ? good / answers.length : null,
        wordsLearned: vocab.items.filter((v) => v.strength > 0).length,
        streak: streak(s),
        levels: [
          ...data.levels.map((l) => {
            const ids = data.modules.filter((m) => m.level === l.id).flatMap((m) => m.units);
            return { cefr: l.cefr, completed: ids.filter((id) => String(id) in s.completed).length, total: ids.length, contentAvailable: true };
          }),
          { cefr: "C2", completed: 0, total: 0, contentAvailable: false },
        ],
        activity,
      };
    },
    async report(i) {
      await delay();
      const s = load();
      s.reports.unshift({ ...i, id: uid(), status: "open", createdAt: new Date().toISOString() });
      save(s);
    },
    async adminLessons() {
      await delay();
      return data.order.map((id) => {
        const u = unit(id)!;
        return {
          id: String(id),
          title: pick(u.title),
          kind: u.kind,
          levelCefr: data.levels.find((l) => l.id === u.level)?.cefr ?? "",
          questionCount: u.questionCount,
          state: u.content ? ("published" as const) : ("draft" as const),
          translationMissing: missing(u.title),
          legacyRef: u.legacyId,
        };
      });
    },
    async adminReports() {
      await delay();
      return load().reports;
    },
    async adminSetReportStatus(id, status) {
      await delay();
      const s = load();
      const r = s.reports.find((x) => x.id === id);
      if (r) r.status = status;
      save(s);
    },
    learningInsights: () => notInFixtures(),
    dailyPlan: () => notInFixtures(),
    startDaily: () => notInFixtures(),
    dialogues: () => notInFixtures(),
    startDialogue: () => notInFixtures(),
    irregularVerbs: () => notInFixtures(),
    listeningCatalogue: () => notInFixtures(),
    startListening: () => notInFixtures(),
    learningProfile: () => notInFixtures(),
    vocabularyGroups: () => notInFixtures(),
    speakingPrompts: () => notInFixtures(),
    checkSpeaking: () => notInFixtures(),
    vocabularyGroup: () => notInFixtures(),
    startVocabularyGroup: () => notInFixtures(),
    startSpeech: () => notInFixtures(),
    speechJob: () => notInFixtures(),
    writingSubmissions: () => notInFixtures(),
    submitWriting: () => notInFixtures(),
    writingSubmission: () => notInFixtures(),
    writingQueue: () => notInFixtures(),
    reviewWriting: () => notInFixtures(),
    newLessonDrafts: () => notInFixtures(),
    createNewLesson: () => notInFixtures(),
    newLessonDraft: () => notInFixtures(),
    publishNewLesson: () => notInFixtures(),
    correctionSource: () => notInFixtures(),
    createCorrectionDraft: () => notInFixtures(),
    correctionDraft: () => notInFixtures(),
    publishCorrection: () => notInFixtures(),
  };
}

const notInFixtures = () => Promise.reject(new ApiError("not_configured", "Content corrections are not simulated in development fixtures", 501));
