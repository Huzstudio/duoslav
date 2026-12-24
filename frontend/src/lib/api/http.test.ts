import { beforeEach, describe, expect, it, vi } from "vitest";
import { ApiError } from "./errors";
import { createHttpClient } from "./http";

type Call = { url: string; init: RequestInit };
let calls: Call[] = [];
let routes: Record<string, (init: RequestInit) => [number, unknown]> = {};

beforeEach(() => {
  calls = [];
  localStorage.clear();
  routes = {
    "GET /api/v1/preferences": () => [200, prefs],
    "GET /api/v1/progress": () => [
      200,
      { xp: 0, completed_lesson_ids: [], active_sessions: [], due_review_count: 0, streak_days: 0, today_xp: 0, study_days: [] },
    ],
  };
  vi.stubGlobal(
    "fetch",
    vi.fn(async (url: string, init: RequestInit) => {
      calls.push({ url, init });
      const handler = routes[`${init.method} ${url}`];
      if (!handler) throw new TypeError("network down");
      const [status, body] = handler(init);
      return new Response(JSON.stringify(body), { status, headers: { "content-type": "application/json" } });
    }),
  );
});

const prefs = {
  locale: "tr",
  timezone: "Europe/Istanbul",
  daily_goal: 30,
  english_variant: "british",
  study_minutes: 15,
  theme: "dark",
  sound: false,
  reduced_motion: true,
  slow_audio: false,
  reminders: false,
  goal: null,
  onboarded: true,
};
const auth = {
  user: {
    id: "u1",
    email: "a@b.test",
    locale: "tr",
    email_verified: true,
    display_name: "Ayşe",
    role: "editor",
    roles: ["learner", "editor"],
    onboarded: true,
    created_at: "2026-10-01T10:00:00Z",
    placement: null,
  },
  csrf_token: "csrf-123",
};

describe("HTTP client contract mapping", () => {
  it("sends the CSRF token from the auth response on later mutations", async () => {
    routes["POST /api/v1/auth/login"] = () => [200, auth];
    routes["POST /api/v1/auth/logout"] = () => [200, { accepted: true }];
    const api = createHttpClient(() => "tr");
    const user = await api.login({ email: "a@b.test", password: "x".repeat(12), turnstileToken: "tok" });
    expect(user.preferences).toMatchObject({ englishVariant: "uk", dailyGoalXp: 30, studyMinutes: 15, theme: "dark", soundEffects: false, reduceMotion: true });
    expect(user).toMatchObject({ displayName: "Ayşe", roles: ["learner", "editor"], onboarded: true, createdAt: "2026-10-01T10:00:00Z" });
    expect(JSON.parse(String(calls[0]!.init.body))).toEqual({ email: "a@b.test", password: "x".repeat(12), turnstile_token: "tok" });
    await api.logout();
    expect((calls.at(-1)!.init.headers as Record<string, string>)["X-CSRF-Token"]).toBe("csrf-123");
  });

  it("maps backend error codes and keeps the request id", async () => {
    routes["POST /api/v1/auth/login"] = () => [400, { error: { code: "invalid_turnstile", message: "Bad Request", request_id: "req-1", retryable: false } }];
    const api = createHttpClient(() => "tr");
    const err = await api.login({ email: "a@b.test", password: "x".repeat(12), turnstileToken: "tok" }).catch((e) => e);
    expect(err).toBeInstanceOf(ApiError);
    expect(err).toMatchObject({ code: "turnstile_failed", requestId: "req-1", retryable: false });
  });

  it("reports network failures as retryable", async () => {
    const api = createHttpClient(() => "tr");
    const err = await api.dashboard().catch((e) => e);
    expect(err).toMatchObject({ code: "network", retryable: true });
  });

  it("turns accepted spelling differences into non-penalising guidance and keeps the submission", async () => {
    routes["POST /api/v1/lesson-sessions/s1/answers"] = () => [
      200,
      {
        question_id: "q1",
        submitted: "its cold",
        result: "correct",
        canonical_answer: "It's cold.",
        explanation: "e",
        guidance: "Standard spelling: It's cold.",
        xp_awarded: 1,
      },
    ];
    const api = createHttpClient(() => "tr");
    const a = await api.submitAnswer("s1", { questionId: "q1", answer: "its cold", operationId: "op-1" });
    expect(a).toMatchObject({ verdict: "accepted_with_guidance", submitted: "its cold", canonical: "It's cold.", guidance: ["standard_spelling"] });
    expect(JSON.parse(String(calls[0]!.init.body))).toEqual({ operation_id: "op-1", question_id: "q1", value: "its cold" });
  });

  const teaching = {
    use: "u",
    form: "A + B\nC + D",
    tip: "",
    text: "",
    covers: "",
    legacy_mistake: "note",
    examples: [{ en: "Hi.", translation: "Привет." }],
    dialogue: ["A: Hi!"],
    vocabulary: [{ word: "hi", meaning: "привет", colloc: "say hi" }],
    mistakes: [],
  };
  const lesson = (locale: "tr" | "ru") => ({
    id: "L1",
    legacy_id: 94,
    level: "A1",
    title: "t",
    recall: "r",
    content_version: "v1",
    explanation: "x",
    translation_status: "unreviewed",
    locale,
    teaching,
    questions: [
      { id: "q1", type: "fill", prompt: "p", availability: "ready" },
      { id: "q2", type: "dict", prompt: "", availability: "requires_media" },
      { id: "q3", type: "write", prompt: "w", availability: "requires_review" },
    ],
  });

  it("resumes an active session in its pinned locale instead of creating a new one", async () => {
    const active = { id: "s9", lesson_id: "L1", content_version: "v1", status: "active", answered_question_ids: ["q1"], locale: "tr" };
    routes["GET /api/v1/lessons/L1?locale=ru"] = () => [200, lesson("ru")];
    routes["GET /api/v1/lessons/L1?locale=tr"] = () => [200, lesson("tr")];
    routes["GET /api/v1/progress"] = () => [
      200,
      { xp: 1, completed_lesson_ids: [], active_sessions: [active], due_review_count: 0, streak_days: 1, today_xp: 1, study_days: [] },
    ];
    const api = createHttpClient(() => "ru");
    const s = await api.startLesson("L1");
    expect(s).toMatchObject({ id: "s9", answeredQuestionIds: ["q1"] });
    expect(s.questions.map((q) => q.id)).toEqual(["q1"]);
    expect(calls.some((c) => c.init.method === "POST")).toBe(false);
    expect(calls.some((c) => c.url === "/api/v1/lessons/L1?locale=tr")).toBe(true);
  });

  it("pins a new session to the lesson locale and reuses the operation id after a dropped response", async () => {
    routes["GET /api/v1/lessons/L1?locale=ru"] = () => [200, lesson("ru")];
    let posts = 0;
    routes["POST /api/v1/lessons/L1/sessions"] = () => {
      posts++;
      if (posts === 1) throw new TypeError("connection reset");
      return [201, { id: "s1", lesson_id: "L1", content_version: "v1", status: "active", answered_question_ids: [], locale: "ru" }];
    };
    const api = createHttpClient(() => "ru");
    await expect(api.startLesson("L1")).rejects.toMatchObject({ code: "network" });
    const s = await api.startLesson("L1");
    const bodies = calls.filter((c) => c.init.method === "POST").map((c) => JSON.parse(String(c.init.body)));
    expect(bodies).toHaveLength(2);
    expect(bodies[0]).toMatchObject({ content_version: "v1", locale: "ru" });
    expect(bodies[1].operation_id).toBe(bodies[0].operation_id);
    expect(s.id).toBe("s1");
  });

  it("maps teaching material and lists unavailable activities explicitly", async () => {
    routes["GET /api/v1/lessons/L1?locale=ru"] = () => [200, lesson("ru")];
    routes["GET /api/v1/curriculum?locale=ru"] = () => [200, { levels: [{ id: "A1", name: "A1" }], lessons: [], modules: [] }];
    const api = createHttpClient(() => "ru");
    const l = await api.lesson("L1");
    expect(l.explanation).toMatchObject({ body: "x", use: "u", form: ["A + B", "C + D"], mistakeNote: "note", tip: undefined });
    expect(l.explanation.vocabulary[0]).toMatchObject({ word: "hi", collocations: "say hi" });
    expect(l).toMatchObject({ contentLocale: "ru", translationUnreviewed: true, questionCount: 1, unavailableCount: 1 });
    expect(l.unavailable).toEqual([{ id: "q2", type: "dict", reason: "requires_media" }]);
  });

  it("replaces preferences with presentation settings and omits an unset goal", async () => {
    routes["PUT /api/v1/preferences"] = (init) => [200, { ...prefs, ...JSON.parse(String(init.body)) }];
    routes["GET /api/v1/auth/me"] = () => [200, auth];
    const api = createHttpClient(() => "tr");
    await api.updatePreferences({ theme: "light", slowAudio: true });
    const body = JSON.parse(String(calls.find((c) => c.init.method === "PUT")!.init.body));
    expect(body).toMatchObject({ theme: "light", slow_audio: true, sound: false, reduced_motion: true, english_variant: "british" });
    expect("goal" in body).toBe(false);
  });

  it("restores a pinned session snapshot with earlier assessments and skipped dictations", async () => {
    const q = (id: string, type: string, availability: string, extra = {}) => ({ id, type, prompt: id, availability, ...extra });
    const active = {
      id: "s9",
      lesson_id: "L1",
      content_version: "v1",
      status: "active",
      locale: "ru",
      answered_question_ids: ["q1"],
      skipped_question_ids: ["d1"],
      questions: [q("q1", "fill", "ready"), q("d1", "dict", "requires_media", { can_skip_listening: true }), q("w1", "write", "requires_review")],
      answers: [{ question_id: "q1", submitted: "its", result: "correct", canonical_answer: "it's", explanation: "", guidance: "g", xp_awarded: 10 }],
    };
    routes["GET /api/v1/lessons/L1?locale=ru"] = () => [200, { ...lesson("ru"), content_version: "v1" }];
    routes["GET /api/v1/progress"] = () => [
      200,
      { xp: 10, completed_lesson_ids: [], active_sessions: [active], due_review_count: 0, streak_days: 1, today_xp: 10, study_days: [] },
    ];
    const api = createHttpClient(() => "ru");
    const s = await api.startLesson("L1");
    expect(s.questions.map((x) => x.id)).toEqual(["q1", "d1"]);
    expect(s.answers.map((a) => [a.questionId, a.verdict])).toEqual([
      ["q1", "accepted_with_guidance"],
      ["d1", "skipped"],
    ]);
    // The writing activity in the snapshot stays out of the session; nothing new was created.
    expect(calls.some((c) => c.init.method === "POST")).toBe(false);
  });

  it("records 'cannot listen' through the skip route without an answer value", async () => {
    routes["POST /api/v1/lesson-sessions/s1/skip"] = () => [
      200,
      { question_id: "d1", result: "skipped", reason: "cannot_listen", xp_awarded: 0, counts_toward_accuracy: false, listening_assessed: false },
    ];
    const api = createHttpClient(() => "tr");
    const a = await api.submitAnswer("s1", { questionId: "d1", answer: "", operationId: "op-9", skip: "cannot_listen" });
    expect(a).toMatchObject({ verdict: "skipped", xpAwarded: 0 });
    expect(JSON.parse(String(calls[0]!.init.body))).toEqual({ operation_id: "op-9", question_id: "d1", reason: "cannot_listen" });
  });

  it("routes practice sessions to the practice endpoints", async () => {
    routes["POST /api/v1/practice-sessions/p1/answers"] = () => [
      200,
      { question_id: "q1", submitted: "x", result: "incorrect", canonical_answer: "y", explanation: "e", guidance: "", xp_awarded: 0 },
    ];
    const api = createHttpClient(() => "tr");
    const a = await api.submitAnswer("p1", { questionId: "q1", answer: "x", operationId: "op-1", mode: "review" });
    expect(a.verdict).toBe("incorrect");
    expect(calls[0]!.url).toBe("/api/v1/practice-sessions/p1/answers");
  });

  it("maps an empty review queue to a dedicated error instead of a failure", async () => {
    routes["POST /api/v1/review/sessions"] = () => [409, { error: { code: "no_due_items", message: "Conflict", request_id: "r", retryable: false } }];
    const api = createHttpClient(() => "tr");
    await expect(api.startReview()).rejects.toMatchObject({ code: "nothing_due", detail: "no_due_items" });
  });
});
