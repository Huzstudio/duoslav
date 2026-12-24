import type { ApiCapabilities, ApiClient } from "./client";
import { ApiError, type ApiErrorCode } from "./errors";
import type { components } from "./schema";
import type {
  AdminLessonRow,
  Assessment,
  ContentReport,
  DailyGoalXp,
  DailyPlan,
  Dashboard,
  LearningPath,
  LearningProfile,
  LessonDetail,
  LessonResult,
  LessonSession,
  Locale,
  PathLesson,
  PlacementResult,
  Preferences,
  ProgressOverview,
  Question,
  ReviewSummary,
  SpeakingFeedback,
  StudyMinutes,
  TopicInsight,
  UnavailableActivity,
  UnitKind,
  VocabularyGroup,
  VocabularyGroupSummary,
  User,
  VocabularyPage,
} from "./types";

/**
 * Real API client for the Rust backend (same origin, /api/v1), mapping the generated
 * contract types (schema.d.ts) to the UI view model. It never fabricates results: any
 * feature the contract lacks throws `not_configured` and is hidden via `capabilities`.
 */
type S = components["schemas"];
const BASE = "/api/v1";

const capabilities: ApiCapabilities = {
  placement: true,
  reviewSessions: true,
  vocabulary: true,
  reports: true,
  admin: true,
  contentCorrections: true,
  roles: true,
  skipListening: true,
  accountDeletion: true,
  adaptive: true,
  passwordMinLength: 12,
};

const codeMap: Record<string, ApiErrorCode> = {
  invalid_credentials: "unauthorized",
  unauthorized: "unauthorized",
  invalid_turnstile: "turnstile_failed",
  rate_limited: "rate_limited",
  operation_conflict: "conflict",
  not_found: "not_found",
  invalid_or_expired_token: "expired_token",
  registration_unavailable: "registration_unavailable",
  invalid_password: "validation",
  invalid_email: "validation",
  invalid_preferences: "validation",
  invalid_answer: "validation",
  invalid_request: "validation",
  invalid_csrf: "forbidden",
  invalid_origin: "forbidden",
  activity_unavailable: "activity_unavailable",
  email_not_verified: "email_not_verified",
  editor_required: "forbidden",
  admin_required: "forbidden",
  independent_reviewer_required: "forbidden",
  invalid_content: "validation",
  invalid_choices: "validation",
  question_id_changed: "validation",
  correction_reason_required: "validation",
  review_note_required: "validation",
  authentication_required: "unauthorized",
  password_required: "validation",
  no_due_items: "nothing_due",
  invalid_report: "validation",
  invalid_resolution: "validation",
  invalid_question: "validation",
  invalid_timezone: "validation",
  invalid_search: "validation",
  invalid_locale: "validation",
  invalid_skip_reason: "validation",
  activity_not_listening: "validation",
  lesson_incomplete: "validation",
  session_incomplete: "validation",
};
const statusMap: Record<number, ApiErrorCode> = {
  401: "unauthorized",
  403: "forbidden",
  404: "not_found",
  409: "conflict",
  422: "validation",
  429: "rate_limited",
};
const fieldOf: Record<string, string> = { invalid_password: "password", invalid_email: "email" };

/** CSRF token returned in Auth bodies; sent back on every mutating request. Memory only. */
let csrf: string | null = null;

async function request<T>(method: string, path: string, body: unknown, locale: string): Promise<T> {
  const headers: Record<string, string> = { Accept: "application/json", "Accept-Language": locale };
  if (body !== undefined) headers["Content-Type"] = "application/json";
  if (method !== "GET" && csrf) headers["X-CSRF-Token"] = csrf;
  let res: Response;
  try {
    res = await fetch(`${BASE}${path}`, {
      method,
      headers,
      credentials: "same-origin",
      cache: "no-store",
      body: body === undefined ? undefined : JSON.stringify(body),
    });
  } catch {
    throw new ApiError("network", "Network request failed", 0);
  }
  const data = await res.json().catch(() => null);
  if (!res.ok) {
    const err = (data as S["Error"] | null)?.error;
    const raw = err?.code ?? "";
    const code = codeMap[raw] ?? statusMap[res.status] ?? (res.status >= 500 ? "server" : "validation");
    const field = fieldOf[raw];
    throw new ApiError(
      code,
      err?.message ?? res.statusText,
      res.status,
      err?.request_id ?? res.headers.get("x-request-id"),
      field ? { [field]: raw } : {},
      err?.retryable,
      raw || null,
    );
  }
  return data as T;
}

const variantIn = (v: string) => (v === "british" ? "uk" : "us");
const variantOut = (v: Preferences["englishVariant"]) => (v === "uk" ? "british" : "american");

function toPreferences(p: S["Preferences"]): Preferences {
  return {
    interfaceLocale: p.locale,
    englishVariant: variantIn(p.english_variant),
    timezone: p.timezone,
    dailyGoalXp: p.daily_goal as DailyGoalXp,
    studyMinutes: p.study_minutes as StudyMinutes,
    goal: p.goal,
    theme: p.theme,
    soundEffects: p.sound,
    reduceMotion: p.reduced_motion,
    reminders: p.reminders,
    slowAudio: p.slow_audio,
  };
}
/** Full replacement (PUT); `goal` is omitted while unset because the contract has no null goal on input. */
const fromPreferences = (p: Preferences): S["PreferenceUpdate"] => ({
  locale: p.interfaceLocale,
  timezone: p.timezone,
  daily_goal: p.dailyGoalXp,
  english_variant: variantOut(p.englishVariant),
  study_minutes: p.studyMinutes,
  theme: p.theme,
  sound: p.soundEffects,
  reduced_motion: p.reduceMotion,
  slow_audio: p.slowAudio,
  reminders: p.reminders,
  ...(p.goal ? { goal: p.goal } : {}),
});

/** Only verified recordings are playable; unverified media is never presented as audio. */
function toQuestion(q: S["Question"]): Question {
  const a = q.audio;
  const split = q.type === "mc" ? q.prompt.lastIndexOf("\n\n") : -1;
  const context = split >= 0 ? q.prompt.slice(0, split) : "";
  const hasReading = context.trim().split(/\s+/).length >= 30;
  return {
    readingContext: hasReading ? context : undefined,
    id: q.id,
    type: q.type,
    prompt: hasReading ? q.prompt.slice(split + 2) : q.prompt,
    options: q.options?.length ? q.options : null,
    tokens: q.words?.length ? q.words : null,
    audio:
      a?.status === "verified" && a.url
        ? {
            src: a.url,
            slowSrc: a.slow_url,
            variants: a.variants && Object.fromEntries(Object.entries(a.variants).map(([accent, v]) => [accent, { src: v.url, slowSrc: v.slow_url }])),
          }
        : a?.status === "synthesized" && a.speech_text
          ? { src: null, slowSrc: null, speechText: a.speech_text }
          : null,
    availability: q.availability,
    canSkipListening: q.can_skip_listening ?? false,
    focus: q.focus ?? null,
  };
}

function toSpeaking(f: S["SpeakingFeedback"]): SpeakingFeedback {
  return { issues: f.issues, wordCount: f.word_count, wordsPerMinute: f.words_per_minute, modelAnswer: f.model_answer };
}

function toAssessment(a: S["Assessment"]): Assessment {
  const guided = a.result === "correct" && a.guidance.trim().length > 0;
  return {
    questionId: a.question_id,
    verdict: a.result === "needs_review" ? "self_review" : a.result === "incorrect" ? "incorrect" : guided ? "accepted_with_guidance" : "correct",
    submitted: a.submitted,
    canonical: a.canonical_answer || null,
    acceptedAnswers: a.canonical_answer ? [a.canonical_answer] : [],
    explanation: a.explanation || null,
    guidance: guided ? ["standard_spelling"] : [],
    xpAwarded: a.xp_awarded,
    errorType: a.error_type ?? null,
    errorHint: a.error_hint ?? null,
    followUpQuestionId: a.follow_up_question_id ?? null,
    itemResults: a.item_results ?? null,
    speakingFeedback: a.speaking_feedback ? toSpeaking(a.speaking_feedback) : null,
    studyItem: a.study_item,
  };
}

const lines = (v: string) =>
  v
    .split("\n")
    .map((l) => l.trim())
    .filter(Boolean);
const opt = (v: string) => v.trim() || undefined;

function toExplanation(l: S["Lesson"]): LessonDetail["explanation"] {
  const t = l.teaching;
  return {
    body: opt(l.explanation),
    studyItems: t.multilingual,
    sources: t.sources,
    outcomes: t.outcomes,
    editorialStatus: t.editorial_status,
    use: opt(t.use),
    form: lines(t.form),
    tip: opt(t.tip),
    covers: opt(t.covers),
    text: lines(t.text),
    examples: t.examples,
    dialogue: t.dialogue,
    mistakes: t.mistakes,
    mistakeNote: opt(t.legacy_mistake),
    vocabulary: t.vocabulary.map((v) => ({
      word: v.word,
      meaning: v.meaning,
      example: v.example,
      collocations: v.colloc,
      note: v.note,
      dictionaryUrl: v.dictionary_url,
    })),
  };
}

/** Non-ready activities are listed explicitly; completion is computed by the backend over ready ones only. */
const unavailableOf = (l: S["Lesson"]): UnavailableActivity[] =>
  l.questions.flatMap((q) =>
    q.availability === "ready" || q.type === "write" ? [] : [{ id: q.id, type: q.type as UnavailableActivity["type"], reason: q.availability }],
  );

const kinds: UnitKind[] = ["grammar", "vocab", "real", "skills", "checkpoint", "test", "placement", "review"];
const toKind = (k: string | undefined): UnitKind | null => (kinds.includes(k as UnitKind) ? (k as UnitKind) : null);

function toReport(r: S["ContentReport"]): ContentReport {
  return {
    id: r.id,
    questionId: r.question_id,
    lessonId: r.lesson_id,
    kind: r.kind,
    message: r.message,
    submitted: r.submitted,
    status: r.status,
    resolution: r.resolution,
    createdAt: r.created_at,
  };
}

/** Operation ids that must survive a reload so a retried start returns the same session. */
function pendingOperation(key: string) {
  let op: string | null = null;
  try {
    op = localStorage.getItem(key);
  } catch {
    // Storage unavailable: retries within this page still reuse the in-memory id.
  }
  if (!op) {
    op = crypto.randomUUID();
    try {
      localStorage.setItem(key, op);
    } catch {
      // See above.
    }
  }
  return { op, done: () => localStorage.removeItem(key) };
}

const skippedAssessment = (questionId: string): Assessment => ({
  questionId,
  verdict: "skipped",
  submitted: "",
  canonical: null,
  acceptedAnswers: [],
  explanation: null,
  guidance: [],
  xpAwarded: 0,
});

const today = (tz: string) => new Intl.DateTimeFormat("en-CA", { timeZone: tz }).format(new Date());

export function createHttpClient(getLocale: () => string): ApiClient {
  const get = <T>(p: string) => request<T>("GET", p, undefined, getLocale());
  const send = <T>(m: string, p: string, b?: unknown) => request<T>(m, p, b ?? {}, getLocale());
  /** Content locale; the contract only localizes into tr and ru. */
  const loc = (): Locale => (getLocale() === "ru" ? "ru" : "tr");

  let prefsCache: Preferences | null = null;
  let curriculumCache: { at: number; locale: Locale; data: S["Curriculum"] } | null = null;
  const lessonCache = new Map<string, S["Lesson"]>();

  const curriculum = async (fresh = false) => {
    const locale = loc();
    if (!fresh && curriculumCache?.locale === locale && Date.now() - curriculumCache.at < 60_000) return curriculumCache.data;
    const data = await get<S["Curriculum"]>(`/curriculum?locale=${locale}`);
    curriculumCache = { at: Date.now(), locale, data };
    return data;
  };
  /** Lessons are fetched per locale: an active session must render in the locale it was pinned to. */
  const lessonRaw = async (id: string, locale: Locale = loc()) => {
    const key = `${locale}:${id}`;
    const cached = lessonCache.get(key);
    if (cached) return cached;
    const l = await get<S["Lesson"]>(`/lessons/${encodeURIComponent(id)}?locale=${locale}`);
    lessonCache.set(key, l);
    return l;
  };
  const preferences = async () => (prefsCache = toPreferences(await get<S["Preferences"]>("/preferences")));
  const progressRaw = () => get<S["Progress"]>("/progress");

  const placementOf = (c: S["Curriculum"] | null, p: S["PlacementResult"] | null | undefined): PlacementResult | null =>
    p ? { cefr: (c && levelName(c, p.level)) || p.level, startLessonId: p.start_lesson_id } : null;

  async function toUser(auth: S["Auth"]): Promise<User> {
    csrf = auth.csrf_token;
    const u = auth.user;
    const [prefs, c] = await Promise.all([preferences(), u.placement ? curriculum().catch(() => null) : null]);
    return {
      id: u.id,
      email: u.email,
      displayName: u.display_name,
      emailVerified: u.email_verified,
      roles: u.roles,
      onboarded: u.onboarded,
      createdAt: u.created_at,
      preferences: prefs,
      placement: placementOf(c, u.placement),
    };
  }

  // The backend has no prerequisite gating yet, so the client does not invent locks either.
  function statuses(c: S["Curriculum"], p: S["Progress"]) {
    const done = new Set(p.completed_lesson_ids);
    const active = new Set(p.active_sessions.filter((s) => s.status === "active").map((s) => s.lesson_id));
    const map = new Map<string, PathLesson["status"]>();
    c.lessons.forEach((l) => map.set(l.id, done.has(l.id) ? "completed" : active.has(l.id) ? "in_progress" : "available"));
    return map;
  }
  const pathLesson = (l: S["LessonSummary"], status: PathLesson["status"]): PathLesson => ({
    id: l.id,
    legacyId: l.legacy_id,
    kind: toKind(l.kind),
    title: l.title,
    recall: l.recall ?? null,
    questionCount: l.question_count,
    status,
    bestAccuracy: null,
    translationMissing: false,
  });
  const levelName = (c: S["Curriculum"], id: string) => c.levels.find((l) => l.id === id)?.name ?? id;

  /** Sessions carry their pinned question snapshot; older payloads fall back to the pinned lesson version. */
  async function buildSession(s: S["Session"]): Promise<LessonSession> {
    let questions = s.questions;
    if (!questions) {
      let lesson = await lessonRaw(s.lesson_id, s.locale);
      if (lesson.content_version !== s.content_version) {
        lessonCache.delete(`${s.locale}:${s.lesson_id}`);
        lesson = await lessonRaw(s.lesson_id, s.locale);
      }
      questions = lesson.questions;
    }
    const skipped = s.skipped_question_ids ?? [];
    return {
      id: s.id,
      lessonId: s.lesson_id,
      mode: "lesson",
      status: s.status,
      contentVersion: s.content_version,
      questions: questions.filter((q) => q.availability === "ready" || (skipped.includes(q.id) && q.can_skip_listening)).map(toQuestion),
      answeredQuestionIds: [...s.answered_question_ids, ...skipped],
      answers: [...(s.answers ?? []).map(toAssessment), ...skipped.map(skippedAssessment)],
    };
  }

  function practiceSession(s: S["PracticeSession"]): LessonSession {
    return {
      id: s.id,
      lessonId: null,
      mode: s.mode,
      status: s.status === "abandoned" ? "completed" : s.status,
      contentVersion: null,
      questions: s.questions.filter((q) => q.availability === "ready").map(toQuestion),
      answeredQuestionIds: s.answers.map((a) => a.question_id),
      answers: s.answers.map(toAssessment),
    };
  }

  async function startPractice(
    mode: "review" | "placement" | "vocabulary" | "daily" | "listening" | "dialogue",
    path: string,
    key: string = mode,
    options: Record<string, string | undefined> = {},
  ) {
    const pending = pendingOperation(`lingo.pending.practice.${key}.${loc()}`);
    const s = await send<S["PracticeSession"]>("POST", path, { operation_id: pending.op, locale: loc(), ...options });
    pending.done();
    return practiceSession(s);
  }

  async function completePractice(sessionId: string, operationId: string): Promise<LessonResult> {
    const r = await send<S["PracticeResult"]>("POST", `/practice-sessions/${encodeURIComponent(sessionId)}/complete`, { operation_id: operationId });
    const [p, prefs, c] = await Promise.all([progressRaw(), prefsCache ?? preferences(), r.placement ? curriculum().catch(() => null) : null]);
    return {
      sessionId,
      lessonId: null,
      mode: r.mode,
      correct: r.correct_count,
      total: r.question_count,
      accuracy: r.question_count ? r.correct_count / r.question_count : 0,
      // Practice never completes lessons; "passed" only drives the results heading.
      passed: true,
      xpEarned: r.xp_awarded,
      streak: { current: p.streak_days, longest: p.streak_days, activeToday: p.today_xp > 0, extendedToday: false },
      dailyGoal: { targetXp: prefs.dailyGoalXp, earnedXp: p.today_xp, date: today(prefs.timezone) },
      mistakes: [],
      next: null,
      placement: placementOf(c, r.placement),
    };
  }

  return {
    mode: "http",
    capabilities,
    async me() {
      try {
        return await toUser(await get<S["Auth"]>("/auth/me"));
      } catch (e) {
        if (e instanceof ApiError && e.code === "unauthorized") return null;
        throw e;
      }
    },
    async register(i) {
      const auth = await send<S["Auth"]>("POST", "/auth/register", {
        email: i.email,
        password: i.password,
        turnstile_token: i.turnstileToken ?? "",
        locale: i.locale,
      });
      csrf = auth.csrf_token;
      return { verificationRequired: !auth.user.email_verified };
    },
    async login(i) {
      return toUser(await send<S["Auth"]>("POST", "/auth/login", { email: i.email, password: i.password, turnstile_token: i.turnstileToken ?? "" }));
    },
    async logout() {
      await send("POST", "/auth/logout");
      csrf = null;
      prefsCache = null;
    },
    requestPasswordReset: (i) => send("POST", "/auth/password-reset", { email: i.email, turnstile_token: i.turnstileToken ?? "", locale: getLocale() }),
    resetPassword: (i) => send("POST", "/auth/password-reset/consume", { token: i.token, password: i.password }),
    verifyEmail: (i) => send("POST", "/auth/verify", { token: i.token }),
    resendVerification: (i) => send("POST", "/auth/verification-resend", { email: i.email, turnstile_token: i.turnstileToken ?? "", locale: getLocale() }),

    async completeOnboarding(i) {
      const prefs = prefsCache ?? (await preferences());
      await send<S["User"]>("POST", "/onboarding/complete", {
        goal: i.goal,
        study_minutes: i.studyMinutes,
        daily_goal: i.dailyGoalXp,
        english_variant: variantOut(i.englishVariant),
        timezone: prefs.timezone || Intl.DateTimeFormat().resolvedOptions().timeZone,
        start: i.start,
      });
      const user = await this.me();
      if (!user) throw new ApiError("unauthorized", "Signed out", 401);
      return user;
    },
    async updatePreferences(patch) {
      const current = prefsCache ?? (await preferences());
      prefsCache = toPreferences(await send<S["Preferences"]>("PUT", "/preferences", fromPreferences({ ...current, ...patch })));
      const user = await this.me();
      if (!user) throw new ApiError("unauthorized", "Signed out", 401);
      return user;
    },
    async updateProfile(patch) {
      await send<S["User"]>("PATCH", "/profile", { display_name: patch.displayName.trim() });
      const user = await this.me();
      if (!user) throw new ApiError("unauthorized", "Signed out", 401);
      return user;
    },
    async deleteAccount(i) {
      const r = await send<S["AccountDeletionResult"]>("DELETE", "/account", { password: i.password });
      csrf = null;
      prefsCache = null;
      return { cleanupPending: r.cleanup_pending };
    },

    async dashboard(): Promise<Dashboard> {
      const [c, p, prefs] = await Promise.all([curriculum(), progressRaw(), prefsCache ?? preferences()]);
      const st = statuses(c, p);
      const next = c.lessons.find((l) => st.get(l.id) === "in_progress" || st.get(l.id) === "available");
      const active = p.active_sessions.find((s) => s.status === "active");
      const activeLesson = active && c.lessons.find((l) => l.id === active.lesson_id);
      // Only ready activities count towards the session; the summary count includes unavailable ones.
      const activeRaw = active ? await lessonRaw(active.lesson_id, active.locale).catch(() => null) : null;
      return {
        level: next ? { cefr: levelName(c, next.level), title: levelName(c, next.level) } : null,
        totalXp: p.xp,
        streak: { current: p.streak_days, longest: p.streak_days, activeToday: p.today_xp > 0 },
        dailyGoal: { targetXp: prefs.dailyGoalXp, earnedXp: p.today_xp, date: today(prefs.timezone) },
        dueReviews: p.due_review_count,
        nextLesson: next ? { ...pathLesson(next, st.get(next.id)!), moduleTitle: null, levelCefr: levelName(c, next.level) } : null,
        resume:
          active && activeLesson
            ? {
                sessionId: active.id,
                lessonId: active.lesson_id,
                lessonTitle: activeLesson.title,
                answered: active.answered_question_ids.length,
                total: activeRaw ? activeRaw.questions.filter((q) => q.availability === "ready").length : activeLesson.question_count,
              }
            : null,
      };
    },
    async learningPath(): Promise<LearningPath> {
      const [c, p] = await Promise.all([curriculum(true), progressRaw()]);
      const st = statuses(c, p);
      const byId = new Map(c.lessons.map((l) => [l.id, l]));
      const levels = c.levels.map((lv) => {
        const modules = c.modules
          .filter((md) => md.level === lv.id)
          .map((md) => ({
            id: md.id,
            title: md.title,
            translationMissing: false,
            lessons: md.lesson_ids.flatMap((id) => {
              const l = byId.get(id);
              return l ? [pathLesson(l, st.get(id)!)] : [];
            }),
          }));
        // Lessons the backend lists without a module still appear, so coverage is never under-reported.
        const grouped = new Set(modules.flatMap((md) => md.lessons.map((l) => l.id)));
        const loose = c.lessons.filter((l) => l.level === lv.id && !grouped.has(l.id)).map((l) => pathLesson(l, st.get(l.id)!));
        if (loose.length) modules.push({ id: `${lv.id}-other`, title: "", translationMissing: false, lessons: loose });
        return {
          id: lv.id,
          cefr: lv.name,
          title: lv.name,
          description: "",
          contentAvailable: modules.some((md) => md.lessons.length > 0),
          modules,
        };
      });
      // C2 is a target level without published content; listed honestly as unavailable.
      if (!c.levels.some((l) => l.name === "C2")) levels.push({ id: "C2", cefr: "C2", title: "C2", description: "", contentAvailable: false, modules: [] });
      return { levels };
    },
    async lesson(id): Promise<LessonDetail> {
      lessonCache.delete(`${loc()}:${id}`);
      const [l, c, p] = await Promise.all([lessonRaw(id), curriculum(), progressRaw()]);
      const active = p.active_sessions.find((x) => x.lesson_id === id && x.status === "active");
      const unavailable = unavailableOf(l);
      return {
        id: l.id,
        contentVersion: l.content_version,
        kind: toKind(c.lessons.find((x) => x.id === l.id)?.kind),
        levelCefr: levelName(c, l.level),
        title: l.title,
        recall: l.recall,
        questionCount: l.questions.filter((q) => q.availability === "ready").length,
        contentLocale: l.translation_status === "missing" ? "tr" : l.locale,
        translationMissing: l.translation_status === "missing",
        translationUnreviewed: l.translation_status === "unreviewed",
        explanation: toExplanation(l),
        unavailableCount: unavailable.length,
        unavailable,
        writingTasks: l.questions.filter((q) => q.type === "write").map((q) => ({ id: q.id, prompt: q.prompt })),
        resumeAnswered: active?.answered_question_ids.length ?? 0,
      };
    },
    async startLesson(lessonId) {
      const [l, p] = await Promise.all([lessonRaw(lessonId), progressRaw()]);
      // An active session keeps its pinned version and questions even if the lesson was corrected since.
      const active = p.active_sessions.find((s) => s.lesson_id === lessonId && s.status === "active");
      if (active) return buildSession(active);
      // Persist the operation id so a retried start after a dropped response returns the same session.
      const pending = pendingOperation(`lingo.pending.start.${lessonId}.${l.content_version}.${l.locale}`);
      const s = await send<S["Session"]>("POST", `/lessons/${encodeURIComponent(lessonId)}/sessions`, {
        operation_id: pending.op,
        content_version: l.content_version,
        locale: l.locale,
      });
      pending.done();
      return buildSession(s);
    },
    startReview: () => startPractice("review", "/review/sessions"),
    startPlacement: () => startPractice("placement", "/placement/sessions"),
    startVocabularyPractice: () => startPractice("vocabulary", "/vocabulary/sessions"),
    async session(id) {
      return practiceSession(await get<S["PracticeSession"]>(`/practice-sessions/${encodeURIComponent(id)}`));
    },
    async submitAnswer(sessionId, i) {
      const lesson = (i.mode ?? "lesson") === "lesson";
      const base = lesson ? "/lesson-sessions" : "/practice-sessions";
      if (i.skip) {
        if (!lesson) throw new ApiError("validation", "Only lesson dictations can be skipped", 400);
        await send<S["SkippedActivity"]>("POST", `${base}/${encodeURIComponent(sessionId)}/skip`, {
          operation_id: i.operationId,
          question_id: i.questionId,
          reason: "cannot_listen",
        });
        return skippedAssessment(i.questionId);
      }
      const a = await send<S["Assessment"]>("POST", `${base}/${encodeURIComponent(sessionId)}/answers`, {
        operation_id: i.operationId,
        question_id: i.questionId,
        value: i.answer,
        ...(i.responseMs !== undefined ? { response_ms: i.responseMs } : {}),
      });
      return toAssessment(a);
    },
    async completeSession(sessionId, i): Promise<LessonResult> {
      if (i.mode && i.mode !== "lesson") return completePractice(sessionId, i.operationId);
      const done = await send<S["Completion"]>("POST", `/lesson-sessions/${encodeURIComponent(sessionId)}/complete`, { operation_id: i.operationId });
      const [p, c, s, prefs] = await Promise.all([
        progressRaw(),
        curriculum(true),
        get<S["Session"]>(`/lesson-sessions/${encodeURIComponent(sessionId)}`),
        prefsCache ?? preferences(),
      ]);
      const idx = c.lessons.findIndex((l) => l.id === s.lesson_id);
      const next = done.completed ? c.lessons[idx + 1] : undefined;
      const prompts = new Map((s.questions ?? []).map((q) => [q.id, q.prompt]));
      return {
        sessionId,
        lessonId: s.lesson_id,
        mode: "lesson",
        correct: done.correct_count,
        total: done.question_count,
        accuracy: done.question_count ? done.correct_count / done.question_count : 0,
        passed: done.completed,
        xpEarned: done.xp_awarded,
        streak: { current: p.streak_days, longest: p.streak_days, activeToday: p.today_xp > 0, extendedToday: false },
        dailyGoal: { targetXp: prefs.dailyGoalXp, earnedXp: p.today_xp, date: today(prefs.timezone) },
        mistakes: (done.mistakes ?? []).map((a) => ({
          questionId: a.question_id,
          prompt: prompts.get(a.question_id) ?? "",
          submitted: a.submitted,
          canonical: a.canonical_answer || null,
          explanation: a.explanation || null,
        })),
        next: next ? { lessonId: next.id, title: next.title } : null,
        excludedActivities: done.unassessed_count,
        skippedActivities: done.skipped_count,
        placement: null,
      };
    },
    // The contract has no abandon endpoint; an active session simply stays resumable.
    abandonSession: async () => undefined,

    async vocabulary(query): Promise<VocabularyPage> {
      const qs = new URLSearchParams();
      if (query.search.trim()) qs.set("search", query.search.trim());
      if (query.dueOnly) qs.set("due_only", "true");
      const page = await get<S["VocabularyPage"]>(`/vocabulary${qs.size ? `?${qs}` : ""}`);
      const c = await curriculum().catch(() => null);
      return {
        total: page.total,
        items: page.items.map((v) => ({
          id: v.id,
          studyItems: v.study,
          lessonId: v.lesson_id,
          lessonTitle: v.lesson_title,
          levelCefr: (c && levelName(c, v.level)) || v.level,
          word: v.word,
          meaning: v.meaning,
          example: v.example ?? undefined,
          collocations: v.collocations ?? undefined,
          note: v.note ?? undefined,
          due: v.due,
          // Review interval grows with successful recall; a month or more is shown as fully learned.
          strength: Math.min(1, v.interval_days / 30),
        })),
      };
    },
    async reviewSummary(): Promise<ReviewSummary> {
      const [r, c] = await Promise.all([get<S["Reviews"]>("/reviews"), curriculum()]);
      const items = r.items.map((it) => ({
        questionId: it.question.id,
        prompt: it.question.prompt,
        lessonTitle: c.lessons.find((l) => l.id === it.lesson_id)?.title ?? it.lesson_id,
        lastAnsweredAt: it.due_at,
      }));
      return { dueCount: items.length, mistakeCount: items.length, items };
    },
    async progress(): Promise<ProgressOverview> {
      const [p, c, prefs, profile] = await Promise.all([
        progressRaw(),
        curriculum(),
        prefsCache ?? preferences(),
        get<S["LearningProfile"]>("/learning/profile").catch(() => null),
      ]);
      const done = new Set(p.completed_lesson_ids);
      const byDate = new Map(p.study_days.map((d) => [d.date, d.xp]));
      const activity = Array.from({ length: 28 }, (_, i) => {
        const d = new Date();
        d.setDate(d.getDate() - (27 - i));
        const date = new Intl.DateTimeFormat("en-CA", { timeZone: prefs.timezone }).format(d);
        return { date, xp: byDate.get(date) ?? 0 };
      });
      return {
        totalXp: p.xp,
        lessonsCompleted: p.completed_lesson_ids.length,
        questionsAnswered: profile?.totals.answered ?? null,
        accuracy: profile?.totals.accuracy ?? null,
        wordsLearned: profile?.totals.words_learned ?? null,
        streak: { current: p.streak_days, longest: p.streak_days, activeToday: p.today_xp > 0 },
        levels: [
          ...c.levels.map((lv) => {
            const ids = c.lessons.filter((l) => l.level === lv.id).map((l) => l.id);
            return { cefr: lv.name, completed: ids.filter((id) => done.has(id)).length, total: ids.length, contentAvailable: ids.length > 0 };
          }),
          ...(c.levels.some((l) => l.name === "C2") ? [] : [{ cefr: "C2", completed: 0, total: 0, contentAvailable: false }]),
        ],
        activity,
      };
    },
    async report(i) {
      if (!i.lessonId || !i.contentVersion) throw new ApiError("validation", "Reports need the lesson version they refer to", 400);
      const pending = pendingOperation(`lingo.pending.report.${i.lessonId}.${i.questionId ?? "lesson"}`);
      await send<S["ContentReport"]>("POST", "/reports", {
        operation_id: pending.op,
        lesson_id: i.lessonId,
        content_version: i.contentVersion,
        question_id: i.questionId,
        kind: i.kind,
        message: i.message,
        submitted: i.submitted,
      });
      pending.done();
    },
    async adminLessons(): Promise<AdminLessonRow[]> {
      const [list, c] = await Promise.all([get<S["AdminLessonList"]>("/admin/lessons"), curriculum()]);
      const legacy = new Map(c.lessons.map((l) => [l.id, l.legacy_id]));
      return list.items.map((l) => ({
        id: l.id,
        title: l.title,
        kind: toKind(l.kind) ?? "grammar",
        levelCefr: levelName(c, l.level),
        questionCount: l.question_count,
        state: l.state,
        translationMissing: l.translation_status === "missing",
        legacyRef: legacy.has(l.id) ? `#${legacy.get(l.id)}` : null,
      }));
    },
    async adminReports() {
      return (await get<S["ReportList"]>("/admin/reports")).items.map(toReport);
    },
    async adminSetReportStatus(id, status, resolution) {
      await send<S["ContentReport"]>("PATCH", `/admin/reports/${encodeURIComponent(id)}`, { status, resolution });
    },

    async correctionSource(lessonId) {
      const l = await get<S["AdminLesson"]>(`/admin/lessons/${encodeURIComponent(lessonId)}`);
      return {
        lessonId: l.id,
        legacyId: l.legacy_id,
        title: l.title,
        levelId: l.level,
        contentVersion: l.content_version,
        translationStatus: l.translation_status,
        questions: l.questions.map((q) => ({ id: q.id, type: q.type, availability: q.availability, answers: q.answers.length })),
        payload: l as unknown as Record<string, unknown>,
      };
    },
    async createCorrectionDraft(lessonId, i) {
      const d = await send<S["DraftCreated"]>("POST", `/admin/lessons/${encodeURIComponent(lessonId)}/drafts`, {
        base_version: i.baseVersion,
        payload: i.payload,
        reason: i.reason,
      });
      return { draftId: d.draft_id };
    },
    async correctionDraft(draftId) {
      const d = await get<S["DraftDetail"]>(`/admin/drafts/${encodeURIComponent(draftId)}`);
      return {
        draftId: d.draft_id,
        lessonId: d.lesson_id,
        baseVersion: d.base_version,
        authorId: d.author_id,
        reason: d.reason,
        publishedBy: d.published_by,
        reviewNote: d.review_note,
        questionCount: d.payload.questions.length,
      };
    },
    async publishCorrection(draftId, reviewNote) {
      const p = await send<S["Publication"]>("POST", `/admin/drafts/${encodeURIComponent(draftId)}/publish`, { review_note: reviewNote });
      // Learner views must not keep serving the superseded version.
      lessonCache.clear();
      curriculumCache = null;
      return { lessonId: p.lesson_id, contentVersion: p.content_version };
    },

    learningInsights: () => get<S["LearningInsights"]>("/learning-insights"),
    async dailyPlan(): Promise<DailyPlan> {
      const [d, c] = await Promise.all([get<S["DailyPlan"]>("/daily"), curriculum()]);
      return {
        lesson: d.lesson
          ? { lessonId: d.lesson.lesson_id, title: d.lesson.title, levelCefr: levelName(c, d.lesson.level), inProgress: d.lesson.in_progress }
          : null,
        lessonCompletedToday: d.lesson_completed_today,
        practice: { availableItems: d.practice.available_items, activeSessionId: d.practice.active_session_id, completedToday: d.practice.completed_today },
        dueTopics: d.due_topic_count,
        weakTopics: d.weak_topic_count,
        prerequisiteGaps: d.prerequisite_gaps,
      };
    },
    startDaily: () => startPractice("daily", "/daily/sessions"),
    dialogues: () => get(`/dialogues?locale=${loc()}`),
    irregularVerbs: () => get(`/irregular-verbs?locale=${loc()}`),
    startDialogue: (id) => startPractice("dialogue", `/dialogues/${encodeURIComponent(id)}/sessions`, `dialogue.${id}`),
    listeningCatalogue: (level) => get(`/listening?locale=${loc()}${level ? `&level=${encodeURIComponent(level)}` : ""}`),
    startListening: (o) =>
      startPractice("listening", "/listening/sessions", `listening.${JSON.stringify(o)}`, {
        level: o.level,
        lesson_id: o.lessonId,
        exercise: o.exercise ?? "mixed",
      }),
    async vocabularyGroups(): Promise<VocabularyGroupSummary[]> {
      const [g, c] = await Promise.all([get<S["VocabularyGroups"]>("/vocabulary/groups"), curriculum()]);
      return g.groups.map((x) => ({
        id: x.id,
        levelCefr: levelName(c, x.level),
        size: x.size,
        new: x.new,
        learning: x.learning,
        learned: x.learned,
        due: x.due,
        lessons: x.lessons,
      }));
    },
    async vocabularyGroup(id): Promise<VocabularyGroup> {
      const [g, c] = await Promise.all([get<S["VocabularyGroup"]>(`/vocabulary/groups/${encodeURIComponent(id)}`), curriculum()]);
      return {
        id: g.id,
        levelCefr: levelName(c, g.level),
        words: g.words.map((w) => ({
          id: w.id,
          word: w.word,
          meaning: w.meaning,
          example: w.example,
          exampleTranslation: w.example_translation,
          studyItems: w.study,
          collocations: w.collocations,
          note: w.note,
          lessonTitle: w.lesson_title,
          status: w.status,
          due: w.due,
        })),
      };
    },
    async speakingPrompts(lessonId) {
      return (await get<S["SpeakingPrompts"]>(`/speaking/prompts?lesson_id=${encodeURIComponent(lessonId)}`)).prompts;
    },
    async checkSpeaking(i) {
      return toSpeaking(
        await send<S["SpeakingFeedback"]>("POST", "/speaking/feedback", {
          prompt_id: i.promptId,
          transcript: i.transcript,
          ...(i.durationMs !== undefined ? { duration_ms: i.durationMs } : {}),
        }),
      );
    },
    startVocabularyGroup: (id) => startPractice("vocabulary", `/vocabulary/groups/${encodeURIComponent(id)}/sessions`, `group.${id}`),
    async learningProfile(): Promise<LearningProfile> {
      const [p, c] = await Promise.all([get<S["LearningProfile"]>("/learning/profile"), curriculum()]);
      const topic = (t: S["LearningTopic"]): TopicInsight => ({
        lessonId: t.lesson_id,
        title: t.title ?? t.lesson_id,
        levelCefr: t.level ? levelName(c, t.level) : "",
        mastery: t.mastery,
        band: t.band,
        learned: t.learned,
        due: t.due,
        attempts: t.attempts,
        accuracy: t.accuracy,
        commonError: (t.common_error as TopicInsight["commonError"]) ?? null,
      });
      return {
        skills: p.skills,
        answered: p.totals.answered,
        accuracy: p.totals.accuracy,
        wordsLearned: p.totals.words_learned,
        topicsLearned: p.totals.topics_learned,
        weakTopics: p.weak_topics.map(topic),
        strongTopics: p.strong_topics.map(topic),
        reviewTopics: p.review_topics.map(topic),
        weakConcepts: p.weak_concepts.map((c) => ({ id: c.id, title: c.title, score: c.score, attempts: c.attempts })),
        errors: p.errors,
      };
    },
    startSpeech: (input) => send("POST", "/speech-jobs", input),
    speechJob: (id) => get(`/speech-jobs/${encodeURIComponent(id)}`),
    async writingSubmissions() {
      return (await get<S["WritingSubmissionList"]>("/writing-submissions")).items;
    },
    submitWriting: (input) => send<S["WritingSubmission"]>("POST", "/writing-submissions", input),
    writingSubmission: (id) => get<S["WritingSubmission"]>(`/writing-submissions/${encodeURIComponent(id)}`),
    async writingQueue() {
      return (await get<S["WritingSubmissionList"]>("/admin/writing-submissions")).items;
    },
    reviewWriting: (id, input) => send<S["WritingSubmission"]>("POST", `/admin/writing-submissions/${encodeURIComponent(id)}/review`, input),
    async newLessonDrafts() {
      return (await get<S["NewLessonDraftList"]>("/admin/new-lessons")).items;
    },
    createNewLesson: (input) => send<S["NewLessonDraft"]>("POST", "/admin/new-lessons", input),
    newLessonDraft: (id) => get<S["NewLessonDraft"]>(`/admin/new-lessons/${encodeURIComponent(id)}`),
    async publishNewLesson(id, reviewNote) {
      const result = await send<S["NewLessonPublication"]>("POST", `/admin/new-lessons/${encodeURIComponent(id)}/publish`, { review_note: reviewNote });
      lessonCache.clear();
      curriculumCache = null;
      return result;
    },
  };
}
