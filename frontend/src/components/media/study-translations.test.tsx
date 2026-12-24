import { screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { renderWithI18n } from "@/test/render";
import type { StudyItem } from "@/lib/api";

vi.mock("@/providers/session", () => ({ useSession: () => ({ user: { preferences: { slowAudio: false } } }) }));
const synthesize = vi.fn();
vi.mock("@/lib/tts/kokoro", async (original) => ({ ...(await original<object>()), synthesize: (...args: unknown[]) => synthesize(...args) }));
const { StudyTranslations } = await import("./study-translations");
const players: FakeAudio[] = [];
class FakeAudio {
  src = "";
  playbackRate = 1;
  play = vi.fn().mockResolvedValue(undefined);
  pause = vi.fn();
  load = vi.fn();
  removeAttribute = vi.fn();
  constructor() {
    players.push(this);
  }
}
const item: StudyItem = {
  id: "lesson:vocabulary:0",
  kind: "vocabulary",
  index: 0,
  en: "neighbour",
  source_sha256: "a".repeat(64),
  translations: {
    tr: {
      text: "komşu",
      status: "unreviewed",
      source: "curriculum",
      audio: { provider: "piper", language: "tr", voice: "tr_TR-dfki-medium", url: "/tr/normal", slow_url: "/tr/slow" },
    },
    ru: {
      text: "сосед",
      status: "unreviewed",
      source: "curriculum",
      audio: { provider: "piper", language: "ru", voice: "ru_RU-denis-medium", url: "/ru/normal", slow_url: "/ru/slow" },
    },
  },
};
describe("native teaching translations", () => {
  beforeEach(() => {
    players.length = 0;
    synthesize.mockReset();
    vi.stubGlobal("Audio", FakeAudio);
  });
  afterEach(() => vi.unstubAllGlobals());
  it("shows aligned Turkish and Russian text with the correct document language", () => {
    renderWithI18n(<StudyTranslations item={item} language="both" />);
    expect(screen.getByText("komşu")).toHaveAttribute("lang", "tr");
    expect(screen.getByText("сосед")).toHaveAttribute("lang", "ru");
  });
  it("uses generated normal/slow native files and stops the previous language without English synthesis", async () => {
    const { unmount } = renderWithI18n(<StudyTranslations item={item} language="both" />);
    await userEvent.click(screen.getByRole("button", { name: "Türkçe yavaş dinle" }));
    await waitFor(() => expect(players[0]?.play).toHaveBeenCalled());
    expect(players[0]).toMatchObject({ src: "/tr/slow", playbackRate: 1 });
    await userEvent.click(screen.getByRole("button", { name: "Русский dinle" }));
    expect(players[0]!.pause).toHaveBeenCalled();
    expect(players[1]!.src).toBe("/ru/normal");
    expect(synthesize).not.toHaveBeenCalled();
    unmount();
    expect(players[1]!.pause).toHaveBeenCalled();
  });
  it("does not replace missing Russian with Turkish or fabricate missing audio", () => {
    renderWithI18n(
      <StudyTranslations
        item={{ ...item, translations: { ...item.translations, ru: { text: null, status: "missing", source: null, audio: null } } }}
        language="ru"
      />,
    );
    expect(screen.getByText("Bu bölümün çevirisi henüz hazırlanmadı.")).toBeVisible();
    expect(screen.queryByText("komşu")).toBeNull();
    expect(screen.queryByRole("button")).toBeNull();
  });
});
