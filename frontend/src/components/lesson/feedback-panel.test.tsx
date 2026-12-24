import { screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { renderWithI18n } from "@/test/render";
import type { Assessment } from "@/lib/api";
import { FeedbackPanel } from "./feedback-panel";

const base: Assessment = {
  questionId: "94-3",
  verdict: "accepted_with_guidance",
  submitted: "its cold",
  canonical: "It's cold.",
  acceptedAnswers: ["It's cold."],
  explanation: null,
  guidance: ["apostrophe"],
};

describe("FeedbackPanel", () => {
  it("shows the learner's exact answer and the standard spelling as non-penalising guidance", () => {
    renderWithI18n(<FeedbackPanel assessment={base} onContinue={vi.fn()} onReport={vi.fn()} continueLabel="Devam" />);
    expect(screen.getByRole("status")).toHaveTextContent("Doğru!");
    expect(screen.getByText("its cold")).toBeInTheDocument();
    expect(screen.getByText(/Kesme işareti eksik ama cevabın doğru sayıldı/)).toHaveTextContent("It's cold.");
    expect(screen.queryByText(/Doğru cevap/)).not.toBeInTheDocument();
  });

  it("shows submitted and correct answers plus the explanation after a mistake", () => {
    renderWithI18n(
      <FeedbackPanel
        assessment={{
          ...base,
          verdict: "incorrect",
          submitted: "Where you are from?",
          canonical: "Where are you from?",
          acceptedAnswers: ["Where are you from?"],
          guidance: [],
          explanation: "be özneden önce.",
        }}
        onContinue={vi.fn()}
        onReport={vi.fn()}
        continueLabel="Devam"
      />,
    );
    expect(screen.getByRole("status")).toHaveTextContent("Yanlış");
    expect(screen.getByText("Where you are from?")).toBeInTheDocument();
    expect(screen.getByText("Where are you from?")).toBeInTheDocument();
    expect(screen.getByText("be özneden önce.")).toBeInTheDocument();
  });

  it("renders Russian guidance", () => {
    renderWithI18n(<FeedbackPanel assessment={base} onContinue={vi.fn()} onReport={vi.fn()} continueLabel="Далее" />, "ru");
    expect(screen.getByText(/Пропущен апостроф/)).toBeInTheDocument();
  });
});
