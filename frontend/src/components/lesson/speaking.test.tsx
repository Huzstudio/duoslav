import { screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import { renderWithI18n } from "@/test/render";

vi.mock("@/providers/api", () => ({ useApi: () => ({ startSpeech: vi.fn(), speechJob: vi.fn() }) }));
vi.mock("@/providers/session", () => ({ useSession: () => ({ user: { preferences: { englishVariant: "us" } } }) }));
const { SpeakingAnswer } = await import("./speaking-answer");
const { SpeakingFeedbackView } = await import("./speaking-feedback");

describe("speaking", () => {
  afterEach(() => {
    delete (window as { webkitSpeechRecognition?: unknown }).webkitSpeechRecognition;
  });

  it("keeps an editable answer and discloses private local processing", async () => {
    const onChange = vi.fn();
    renderWithI18n(<SpeakingAnswer value="" onChange={onChange} locked={false} />);
    expect(screen.getByRole("button", { name: "Kaydı başlat" })).toBeInTheDocument();
    expect(screen.getByText(/yerel modelle işlendikten sonra silinir/)).toBeInTheDocument();
    await userEvent.type(screen.getByRole("textbox"), "I");
    expect(onChange).toHaveBeenLastCalledWith("I");
  });

  it("shows the points, the model answer and what was not judged", () => {
    renderWithI18n(
      <SpeakingFeedbackView
        feedback={{
          issues: [{ code: "third_person_s", message: "he/she/it ile fiil -s alır." }],
          wordCount: 5,
          wordsPerMinute: 90,
          modelAnswer: "She works in a bank.",
        }}
      />,
    );
    expect(screen.getByText("he/she/it ile fiil -s alır.")).toBeInTheDocument();
    expect(screen.getByText("She works in a bank.")).toBeInTheDocument();
    expect(screen.getByText(/Dakikada 90 kelime · Telaffuz ve akıcılık değerlendirilmez./)).toBeInTheDocument();
  });
});

describe("SpeakingCard", () => {
  it("asks a lesson question, checks the answer once and offers another question", async () => {
    const api = {
      speakingPrompts: vi.fn().mockResolvedValue([
        { id: "105:speak:0", question: "Do you work at weekends?" },
        { id: "105:speak:2", question: "What time does she finish?" },
      ]),
      checkSpeaking: vi.fn().mockResolvedValue({ issues: [], wordCount: 4, wordsPerMinute: null, modelAnswer: "No, I don't." }),
    };
    vi.doMock("@/providers/api", () => ({ useApi: () => api }));
    const { SpeakingCard } = await import("./speaking-card");
    renderWithI18n(<SpeakingCard lessonId="105" />);
    expect(await screen.findByText("Do you work at weekends?")).toBeInTheDocument();
    await userEvent.type(screen.getByLabelText("Cevabını yaz"), "No I don't");
    await userEvent.click(screen.getByRole("button", { name: "Geri bildirim al" }));
    expect(api.checkSpeaking).toHaveBeenCalledWith({ promptId: "105:speak:0", transcript: "No I don't", durationMs: undefined });
    expect(await screen.findByText("No, I don't.")).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Geri bildirim al" })).toBeNull();
    await userEvent.click(screen.getByRole("button", { name: "Başka soru" }));
    expect(screen.getByText("What time does she finish?")).toBeInTheDocument();
  });
});
