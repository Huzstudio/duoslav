import { screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import type { ApiClient, DailyPlan } from "@/lib/api";
import { renderWithI18n } from "@/test/render";

const push = vi.fn();
const api = { startDaily: vi.fn() } as unknown as ApiClient & { startDaily: ReturnType<typeof vi.fn> };
vi.mock("@/providers/api", () => ({ useApi: () => api }));
vi.mock("next/navigation", () => ({ useRouter: () => ({ push }) }));

const { TodayCard } = await import("./today-card");

const plan: DailyPlan = {
  lesson: { lessonId: "105", title: "Present Simple soruları", levelCefr: "A1", inProgress: false },
  lessonCompletedToday: false,
  practice: { availableItems: 12, activeSessionId: null, completedToday: false },
  dueTopics: 2,
  weakTopics: 1,
  prerequisiteGaps: [],
};

describe("TodayCard", () => {
  it("starts with the new lesson when it is not done yet", () => {
    renderWithI18n(<TodayCard plan={plan} />);
    expect(screen.getByRole("link", { name: "Bugünkü çalışmana başla" })).toHaveAttribute("href", "/lesson/105");
    expect(screen.getByText("12 soru · tekrar, zayıf noktalar ve kelimeler")).toBeInTheDocument();
  });

  it("mentions weak prerequisites without blocking the lesson", () => {
    renderWithI18n(<TodayCard plan={{ ...plan, prerequisiteGaps: [{ id: "to_be", title: "to be (am/is/are)" }] }} />);
    expect(screen.getByText(/önce bunları tekrar etmek faydalı olabilir: to be \(am\/is\/are\)/)).toBeInTheDocument();
    expect(screen.getByRole("link", { name: "Bugünkü çalışmana başla" })).toHaveAttribute("href", "/lesson/105");
  });

  it("continues an unfinished lesson first", () => {
    renderWithI18n(<TodayCard plan={{ ...plan, lesson: { ...plan.lesson!, inProgress: true } }} />);
    expect(screen.getByText("Yarım kalan ders")).toBeInTheDocument();
    expect(screen.getByRole("link", { name: "Çalışmana devam et" })).toHaveAttribute("href", "/lesson/105");
  });

  it("then starts the mixed practice with one button", async () => {
    api.startDaily.mockResolvedValue({ id: "d1" });
    renderWithI18n(<TodayCard plan={{ ...plan, lessonCompletedToday: true }} />);
    await userEvent.click(screen.getByRole("button", { name: "Çalışmana devam et" }));
    expect(api.startDaily).toHaveBeenCalledTimes(1);
    expect(push).toHaveBeenCalledWith("/session/d1");
  });

  it("resumes an active practice and reports a finished day", () => {
    const { unmount } = renderWithI18n(<TodayCard plan={{ ...plan, lessonCompletedToday: true, practice: { ...plan.practice, activeSessionId: "d2" } }} />);
    expect(screen.getByRole("link", { name: "Çalışmana devam et" })).toHaveAttribute("href", "/session/d2");
    unmount();
    renderWithI18n(<TodayCard plan={{ ...plan, lessonCompletedToday: true, practice: { availableItems: 0, activeSessionId: null, completedToday: true } }} />);
    expect(screen.getByText(/Bugünlük planın tamam/)).toBeInTheDocument();
  });
});
