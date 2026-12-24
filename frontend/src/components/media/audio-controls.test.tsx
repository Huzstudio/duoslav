import { act, screen, waitFor, fireEvent } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { renderWithI18n } from "@/test/render";
import { I18nProvider } from "@/i18n/provider";
import type { TtsProgress } from "@/lib/tts/protocol";

const synthesize = vi.fn();
const ready = vi.fn(() => false);
vi.mock("@/lib/tts/kokoro", async (original) => ({
  ...(await original<object>()),
  synthesize: (...args: unknown[]) => synthesize(...args),
  isKokoroReady: () => ready(),
}));
const { AudioControls } = await import("./audio-controls");

const players: FakeAudio[] = [];
class FakeAudio {
  src = "";
  playbackRate = 1;
  onended: (() => void) | null = null;
  onerror: (() => void) | null = null;
  play = vi.fn().mockResolvedValue(undefined);
  pause = vi.fn();
  load = vi.fn();
  removeAttribute = vi.fn();
  constructor() {
    players.push(this);
  }
}
const source = { src: null, slowSrc: null, speechText: "What time do you get up?" };

describe("Kokoro AudioControls", () => {
  beforeEach(() => {
    players.length = 0;
    synthesize.mockReset().mockResolvedValue(new Blob(["wav"], { type: "audio/wav" }));
    ready.mockReturnValue(false);
    vi.stubGlobal("Audio", FakeAudio);
    vi.spyOn(URL, "createObjectURL").mockReturnValue("blob:kokoro");
    vi.spyOn(URL, "revokeObjectURL").mockImplementation(() => {});
  });
  afterEach(() => {
    vi.restoreAllMocks();
    vi.unstubAllGlobals();
  });

  it("waits for a listen gesture before downloading; retrieves ready speech and slows playback with pitch preservation", async () => {
    renderWithI18n(<AudioControls audio={source} variant="uk" autoPlay />);
    expect(synthesize).not.toHaveBeenCalled();
    expect(screen.getByText(/Kokoro ile yapay ses/)).toHaveTextContent("Britanya İngilizcesi");
    await userEvent.click(screen.getByRole("button", { name: "Yavaş dinle" }));
    await waitFor(() => expect(players[0]?.play).toHaveBeenCalled());
    expect(synthesize).toHaveBeenCalledWith(source.speechText, "uk", "primary", true, expect.any(AbortSignal), expect.any(Function));
    expect(players[0]).toMatchObject({ src: "blob:kokoro", playbackRate: 0.75, preservesPitch: true });
  });

  it("cancels pending generation on source change and never plays stale audio", async () => {
    let finish!: (blob: Blob) => void;
    synthesize.mockImplementationOnce((_t, _v, _s, _slow, _signal, progress: (p: TtsProgress) => void) => {
      progress({ phase: "loading", percent: 42 });
      return new Promise<Blob>((resolve) => {
        finish = resolve;
      });
    });
    const { rerender } = renderWithI18n(<AudioControls audio={source} variant="us" />);
    await userEvent.click(screen.getByRole("button", { name: "Dinle" }));
    expect(screen.getByRole("status")).toHaveTextContent("42%");
    const signal = synthesize.mock.calls[0]![4] as AbortSignal;
    rerender(
      <I18nProvider initialLocale="tr">
        <AudioControls audio={{ ...source, speechText: "Next question." }} variant="us" />
      </I18nProvider>,
    );
    expect(signal.aborted).toBe(true);
    await act(async () => {
      finish(new Blob(["old"]));
    });
    expect(players[0]!.play).not.toHaveBeenCalled();
  });

  it("stops the previous control, retries synthesis failures, and releases object URLs on unmount", async () => {
    synthesize.mockRejectedValueOnce(new Error("offline"));
    const { unmount } = renderWithI18n(
      <>
        <AudioControls audio={source} variant="us" />
        <AudioControls audio={{ ...source, speechText: "Second." }} variant="uk" />
      </>,
    );
    await userEvent.click(screen.getAllByRole("button", { name: "Dinle" })[0]!);
    expect(screen.getByRole("alert")).toHaveTextContent("tekrar dene");
    await userEvent.click(screen.getAllByRole("button", { name: "Dinle" })[0]!);
    await waitFor(() => expect(players[1]!.play).toHaveBeenCalled());
    await userEvent.click(screen.getByRole("button", { name: "Dinle" }));
    expect(players[1]!.pause).toHaveBeenCalled();
    await waitFor(() => expect(players[2]!.play).toHaveBeenCalled());
    unmount();
    expect(URL.revokeObjectURL).toHaveBeenCalledTimes(2);
  });

  it("does not restart a manual listen when the pending autoplay timer expires", async () => {
    vi.useFakeTimers();
    try {
      renderWithI18n(<AudioControls audio={{ src: "/ready.mp3", slowSrc: null }} variant="us" autoPlay />);
      await act(async () => {
        fireEvent.click(screen.getByRole("button", { name: "Dinle" }));
      });
      await act(async () => {
        vi.advanceTimersByTime(300);
      });
      expect(players).toHaveLength(1);
      expect(players[0]!.play).toHaveBeenCalledTimes(1);
    } finally {
      vi.useRealTimers();
    }
  });

  it("keeps recorded media and its separate slow recording playable", async () => {
    renderWithI18n(<AudioControls audio={{ src: "/normal.wav", slowSrc: "/slow.wav" }} variant="us" />);
    await userEvent.click(screen.getByRole("button", { name: "Yavaş dinle" }));
    expect(players[0]).toMatchObject({ src: "/slow.wav", playbackRate: 1 });
    expect(synthesize).not.toHaveBeenCalled();
  });
});
