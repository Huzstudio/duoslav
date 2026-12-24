import { screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import { renderWithI18n } from "@/test/render";

const synthesize = vi.fn().mockResolvedValue(new Blob(["audio"]));
vi.mock("@/lib/tts/kokoro", async (original) => ({ ...(await original<object>()), synthesize: (...args: unknown[]) => synthesize(...args) }));
vi.mock("@/providers/session", () => ({ useSession: () => ({ user: { preferences: { englishVariant: "uk", slowAudio: true } } }) }));
const { SpeakButton } = await import("./speak-button");

describe("SpeakButton", () => {
  afterEach(() => {
    vi.restoreAllMocks();
    vi.unstubAllGlobals();
    synthesize.mockClear();
  });
  it("does not render a control for empty text", () => {
    renderWithI18n(<SpeakButton text=" " />);
    expect(screen.queryByRole("button")).toBeNull();
  });
  it("uses Kokoro with the learner's accent, speed and the dialogue speaker", async () => {
    const play = vi.fn().mockResolvedValue(undefined);
    vi.stubGlobal(
      "Audio",
      class {
        play = play;
        pause = vi.fn();
        load = vi.fn();
        removeAttribute = vi.fn();
      },
    );
    vi.spyOn(URL, "createObjectURL").mockReturnValue("blob:voice");
    vi.spyOn(URL, "revokeObjectURL").mockImplementation(() => {});
    renderWithI18n(<SpeakButton text="neighbour" speaker="secondary" />);
    await userEvent.click(screen.getByRole("button", { name: "“neighbour” dinle" }));
    await waitFor(() => expect(play).toHaveBeenCalled());
    expect(synthesize).toHaveBeenCalledWith("neighbour", "uk", "secondary", true, expect.any(AbortSignal), expect.any(Function));
    expect(screen.getByRole("button", { name: "Durdur" })).toHaveAttribute("aria-pressed", "true");
  });
});
