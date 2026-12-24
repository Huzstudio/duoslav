import { screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { ApiClient } from "@/lib/api";
import { ApiError } from "@/lib/api/errors";
import type { Assessment, LessonSession, User } from "@/lib/api/types";
import { renderWithI18n } from "@/test/render";

const api = {
  mode: "http",
  capabilities: { reports: false, skipListening: false },
  submitAnswer: vi.fn(),
  completeSession: vi.fn(),
  session: vi.fn(),
} as unknown as ApiClient & {
  submitAnswer: ReturnType<typeof vi.fn>;
  completeSession: ReturnType<typeof vi.fn>;
  session: ReturnType<typeof vi.fn>;
};
vi.mock("@/components/media/audio-controls", () => ({ AudioControls: () => null }));
vi.mock("@/providers/api", () => ({ useApi: () => api }));
vi.mock("@/providers/session", () => ({
  useSession: () => ({ user: { preferences: { soundEffects: false, englishVariant: "us", slowAudio: false } } as unknown as User }),
}));

const { LessonPlayer } = await import("./lesson-player");

const session: LessonSession = {
  id: "s1",
  lessonId: "94",
  mode: "lesson",
  status: "active",
  questions: [
    { id: "94-0", type: "fill", prompt: "___ you from Izmir?", options: null, tokens: null, audio: null, availability: "ready" },
    { id: "94-1", type: "fill", prompt: "She ___ a doctor.", options: null, tokens: null, audio: null, availability: "ready" },
  ],
  contentVersion: "v1",
  answeredQuestionIds: [],
  answers: [],
};
const ok = (questionId: string, submitted: string): Assessment => ({
  questionId,
  verdict: "correct",
  submitted,
  canonical: submitted,
  acceptedAnswers: [submitted],
  explanation: null,
  guidance: [],
});

describe("LessonPlayer", () => {
  beforeEach(() => {
    localStorage.clear();
    api.capabilities.skipListening = false;
    api.submitAnswer.mockReset();
    api.completeSession.mockReset();
    api.session.mockReset();
  });

  it("times each answer, explains a classified mistake and loads the daily follow-up", async () => {
    const daily: LessonSession = {
      ...session,
      id: "d1",
      lessonId: null,
      mode: "daily",
      questions: [
        { ...session.questions[0]!, focus: { kind: "review", title: "Present Simple" } },
        { ...session.questions[1]!, focus: { kind: "vocabulary", title: null } },
      ],
    };
    const followUp = { ...session.questions[0]!, id: "94-5", prompt: "___ she work here?", focus: { kind: "follow_up" as const, title: "Present Simple" } };
    api.submitAnswer.mockResolvedValue({
      ...ok("94-0", "Are"),
      verdict: "incorrect",
      canonical: "Do",
      errorType: "TO_BE_VS_DO",
      errorHint: "Eylem fiilleriyle do/does kullanılır.",
      followUpQuestionId: "94-5",
    });
    api.session.mockResolvedValue({ ...daily, questions: [...daily.questions, followUp] });
    const user = userEvent.setup();
    renderWithI18n(<LessonPlayer session={daily} contentLocale="tr" onFinished={vi.fn()} onExit={vi.fn()} />);
    expect(screen.getByText("Tekrar zamanı · Present Simple")).toBeInTheDocument();
    await user.type(screen.getByLabelText("Cevabın"), "Are{Enter}");
    expect(await screen.findByText("Eylem fiilleriyle do/does kullanılır.")).toBeInTheDocument();
    expect(screen.getByText("to be / do karışıklığı:")).toBeInTheDocument();
    const sent = api.submitAnswer.mock.calls[0]![1];
    expect(sent).toMatchObject({ mode: "daily", answer: "Are" });
    expect(sent.responseMs).toEqual(expect.any(Number));
    expect(sent.responseMs).toBeGreaterThanOrEqual(0);
    await waitFor(() => expect(screen.getByText("1/3")).toBeInTheDocument());
    expect(api.session).toHaveBeenCalledWith("d1");
  });

  it("reopens the lesson rule mid-practice without losing the typed answer", async () => {
    const rule = {
      rule: "Do/does is used with action verbs; be with adjectives.",
      form: ["Do you like coffee?"],
      text: [],
      examples: [],
      dialogue: [],
      mistakes: [{ wrong: "Are you like coffee?", right: "Do you like coffee?", why: "like is an action verb" }],
      vocabulary: [],
    };
    renderWithI18n(<LessonPlayer session={session} contentLocale="tr" rule={rule} onFinished={vi.fn()} onExit={vi.fn()} />);
    await userEvent.type(screen.getByRole("textbox"), "Are");
    await userEvent.click(screen.getByRole("button", { name: "Kuralı gör" }));
    expect(screen.getByText("Are you like coffee?")).toBeInTheDocument();
    expect(api.submitAnswer).not.toHaveBeenCalled();
    expect(screen.getByRole("textbox", { hidden: true })).toHaveValue("Are");
  });

  it("offers no rule button for mixed practice sessions", () => {
    renderWithI18n(<LessonPlayer session={session} contentLocale="tr" onFinished={vi.fn()} onExit={vi.fn()} />);
    expect(screen.queryByRole("button", { name: "Kuralı gör" })).toBeNull();
  });

  it("disables checking until an answer exists", () => {
    renderWithI18n(<LessonPlayer session={session} contentLocale="tr" onFinished={vi.fn()} onExit={vi.fn()} />);
    expect(screen.getByRole("button", { name: "Kontrol et" })).toBeDisabled();
  });

  it("keeps the typed answer after a network failure and retries with the same operation id", async () => {
    api.submitAnswer.mockRejectedValueOnce(new ApiError("network", "offline", 0)).mockResolvedValueOnce(ok("94-0", "Are"));
    const user = userEvent.setup();
    renderWithI18n(<LessonPlayer session={session} contentLocale="tr" onFinished={vi.fn()} onExit={vi.fn()} />);
    await user.type(screen.getByLabelText("Cevabın"), "Are{Enter}");
    expect(await screen.findByText(/Cevabın gönderilemedi ama kaybolmadı/)).toBeInTheDocument();
    expect(screen.getByLabelText("Cevabın")).toHaveValue("Are");
    expect(JSON.parse(localStorage.getItem("lingo.pending.answer.s1")!)).toMatchObject({ questionId: "94-0", answer: "Are" });

    await user.click(screen.getByRole("button", { name: "Tekrar dene" }));
    await screen.findByText("Doğru!");
    const [first, second] = api.submitAnswer.mock.calls;
    expect(first![1].operationId).toBe(second![1].operationId);
    expect(localStorage.getItem("lingo.pending.answer.s1")).toBeNull();
  });

  it("retries a listening skip with its original reason and operation id", async () => {
    api.capabilities.skipListening = true;
    api.submitAnswer
      .mockRejectedValueOnce(new ApiError("network", "lost response", 0))
      .mockResolvedValueOnce({ ...ok("tone", ""), verdict: "skipped", canonical: "" });
    const user = userEvent.setup();
    const listening: LessonSession = {
      ...session,
      questions: [{ ...session.questions[0]!, id: "tone", type: "dict", audio: { src: "/test-tone.wav", slowSrc: null }, canSkipListening: true }],
    };
    renderWithI18n(<LessonPlayer session={listening} contentLocale="tr" onFinished={vi.fn()} onExit={vi.fn()} />);
    await user.click(screen.getByRole("button", { name: "Şu an dinleyemiyorum" }));
    await screen.findByText(/Cevabın gönderilemedi ama kaybolmadı/);
    await user.click(screen.getByRole("button", { name: "Tekrar dene" }));
    await screen.findByText("Atlandı");
    expect(api.submitAnswer).toHaveBeenCalledTimes(2);
    expect(api.submitAnswer.mock.calls[0]).toEqual(api.submitAnswer.mock.calls[1]);
    expect(api.submitAnswer.mock.calls[1]![1]).toMatchObject({ skip: "cannot_listen", answer: "" });
    expect(localStorage.getItem("lingo.pending.answer.s1")).toBeNull();
  });

  it("resumes at the first unanswered question and completes once", async () => {
    api.submitAnswer.mockResolvedValue(ok("94-1", "is"));
    api.completeSession.mockResolvedValue({ sessionId: "s1", mistakes: [] });
    const onFinished = vi.fn();
    const user = userEvent.setup();
    renderWithI18n(
      <LessonPlayer session={{ ...session, answeredQuestionIds: ["94-0"], answers: [] }} contentLocale="tr" onFinished={onFinished} onExit={vi.fn()} />,
    );
    expect(screen.getByText(/a doctor/)).toBeInTheDocument();
    await user.type(screen.getByLabelText("Cevabın"), "is{Enter}");
    await user.click(await screen.findByRole("button", { name: "Dersi bitir" }));
    await waitFor(() => expect(onFinished).toHaveBeenCalledTimes(1));
    expect(api.completeSession).toHaveBeenCalledTimes(1);
    expect(api.completeSession.mock.calls[0]![1].operationId).toEqual(expect.any(String));
  });
});
