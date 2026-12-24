"use client";

import { Keyboard, LayoutGrid, Undo2 } from "lucide-react";
import { useEffect, useRef, useState, type PointerEvent as ReactPointerEvent } from "react";
import { Button } from "@/components/ui";
import { useI18n } from "@/i18n/provider";
import { cn } from "@/lib/cn";
import { DRAG_THRESHOLD, inside, insertionIndex, place, type Box } from "./order-drag";
import { TextAnswer } from "./text-answer";

const tile =
  "min-h-11 touch-none select-none rounded-control border-2 border-line bg-surface px-3 py-1.5 text-base font-semibold text-ink shadow-press transition-transform active:enabled:translate-y-[2px] active:enabled:shadow-none disabled:cursor-default";

type Mode = "cards" | "typing";
/** A click arriving this soon after a handled pointer press belongs to that press. */
const CLICK_AFTER_POINTER_MS = 400;
const MODE_KEY = "lingo.order.mode";
const readMode = (): Mode => {
  try {
    return localStorage.getItem(MODE_KEY) === "typing" ? "typing" : "cards";
  } catch {
    return "cards";
  }
};

type Drag = { token: number; fromPos: number | null; x0: number; y0: number; x: number; y: number; active: boolean; index: number | null };

/**
 * Building from cards: words into a sentence, or (with `letters`) letters into a word. Cards can
 * be tapped, dragged into place (and dragged again to reorder or back out), or the answer can be
 * typed instead; the chosen way is remembered on this device. Keyboard: Enter/Space on a card,
 * Backspace removes the last one.
 */
export function OrderQuestion({
  tokens,
  onChange,
  locked,
  letters = false,
}: {
  tokens: string[];
  onChange: (v: string) => void;
  locked: boolean;
  letters?: boolean;
}) {
  const { m, f } = useI18n();
  const joiner = letters ? "" : " ";
  const [mode, setMode] = useState<Mode>(readMode);
  const [picked, setPicked] = useState<number[]>([]);
  const [typed, setTyped] = useState("");
  const [drag, setDrag] = useState<Drag | null>(null);
  const dragRef = useRef<Drag | null>(null);
  const zone = useRef<HTMLDivElement>(null);
  const placedEls = useRef<(HTMLButtonElement | null)[]>([]);
  // A pointer press already handled as a tap or drop must not run again as the click the browser
  // may send right after it; keyboard activation (no pointer) always goes through.
  const handledAt = useRef(0);

  const built = picked.map((i) => tokens[i]).join(joiner);
  useEffect(() => {
    onChange(mode === "typing" ? typed : built);
  }, [mode, typed, built, onChange]);
  useEffect(() => {
    if (locked || mode !== "cards") return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Backspace" && !(e.target instanceof HTMLInputElement || e.target instanceof HTMLTextAreaElement)) {
        e.preventDefault();
        setPicked((p) => p.slice(0, -1));
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [locked, mode]);

  const switchMode = (next: Mode) => {
    // Typing starts from whatever was already built with the cards.
    if (next === "typing" && !typed) setTyped(built);
    setMode(next);
    try {
      localStorage.setItem(MODE_KEY, next);
    } catch {
      // Remembering the choice is a convenience only.
    }
  };

  const boxesExcept = (skip: number | null): Box[] =>
    placedEls.current
      .slice(0, picked.length)
      .filter((_, i) => i !== skip)
      .map((el) => el?.getBoundingClientRect() ?? { left: 0, right: 0, top: 0, bottom: 0 });

  const down = (e: ReactPointerEvent<HTMLButtonElement>, token: number, fromPos: number | null) => {
    if (locked || e.button !== 0) return;
    e.currentTarget.setPointerCapture?.(e.pointerId);
    dragRef.current = { token, fromPos, x0: e.clientX, y0: e.clientY, x: e.clientX, y: e.clientY, active: false, index: null };
  };
  const move = (e: ReactPointerEvent<HTMLButtonElement>) => {
    const d = dragRef.current;
    if (!d) return;
    const active = d.active || Math.hypot(e.clientX - d.x0, e.clientY - d.y0) > DRAG_THRESHOLD;
    if (!active) return;
    const area = zone.current?.getBoundingClientRect();
    const over = area && inside(area, e.clientX, e.clientY);
    const next = { ...d, active, x: e.clientX, y: e.clientY, index: over ? insertionIndex(boxesExcept(d.fromPos), e.clientX, e.clientY) : null };
    dragRef.current = next;
    setDrag(next);
  };
  const up = (e: ReactPointerEvent<HTMLButtonElement>) => {
    const d = dragRef.current;
    dragRef.current = null;
    setDrag(null);
    if (!d) return;
    handledAt.current = e.timeStamp;
    if (!d.active) {
      // A tap: add from the bank, or take a placed card back out.
      setPicked((p) => (d.fromPos === null ? [...p, d.token] : p.filter((_, j) => j !== d.fromPos)));
    } else if (d.index !== null) {
      const to = d.index;
      setPicked((p) => place(p, d.token, d.fromPos, to));
    } else if (d.fromPos !== null) {
      // Dragged out of the answer: back to the bank.
      const from = d.fromPos;
      setPicked((p) => p.filter((_, j) => j !== from));
    }
  };
  const cancel = () => {
    dragRef.current = null;
    setDrag(null);
  };
  const click = (action: () => void) => (e: { timeStamp: number }) => {
    if (handledAt.current && e.timeStamp - handledAt.current < CLICK_AFTER_POINTER_MS) return;
    action();
  };

  const handlers = (token: number, fromPos: number | null) => ({
    onPointerDown: (e: ReactPointerEvent<HTMLButtonElement>) => down(e, token, fromPos),
    onPointerMove: move,
    onPointerUp: up,
    onPointerCancel: cancel,
  });

  const placedView = picked.map((ti, pos) => (
    <button
      key={ti}
      ref={(el) => {
        placedEls.current[pos] = el;
      }}
      type="button"
      className={cn(tile, "animate-pop", drag?.active && drag.fromPos === pos && "opacity-30")}
      disabled={locked}
      {...handlers(ti, pos)}
      onClick={click(() => setPicked((p) => p.filter((_, j) => j !== pos)))}
      aria-label={f(letters ? m.lesson.removeLetter : m.lesson.removeWord, { word: tokens[ti]! })}
    >
      {tokens[ti]}
    </button>
  ));
  if (drag?.active && drag.index !== null) {
    // Show where the card will land; positions count the other cards only.
    let seen = 0;
    const at = placedView.findIndex((_, pos) => pos !== drag.fromPos && seen++ === drag.index);
    placedView.splice(at === -1 ? placedView.length : at, 0, <span key="caret" aria-hidden className="h-11 w-1 self-center rounded-full bg-brand" />);
  }

  return (
    <div className="flex flex-col gap-5">
      <div className="flex justify-end gap-1" role="group" aria-label={m.lesson.answerWay}>
        <Button
          variant={mode === "cards" ? "secondary" : "ghost"}
          size="sm"
          aria-pressed={mode === "cards"}
          onClick={() => switchMode("cards")}
          disabled={locked}
        >
          <LayoutGrid className="size-4" aria-hidden /> {m.lesson.withCards}
        </Button>
        <Button
          variant={mode === "typing" ? "secondary" : "ghost"}
          size="sm"
          aria-pressed={mode === "typing"}
          onClick={() => switchMode("typing")}
          disabled={locked}
        >
          <Keyboard className="size-4" aria-hidden /> {m.lesson.byTyping}
        </Button>
      </div>
      {mode === "typing" ? (
        <TextAnswer value={typed} onChange={setTyped} locked={locked} label={letters ? m.lesson.yourWord : m.lesson.yourSentence} autoFocus />
      ) : (
        <>
          <div>
            <p id="order-sentence" className="mb-2 text-sm font-bold text-ink-subtle">
              {letters ? m.lesson.yourWord : m.lesson.yourSentence}
            </p>
            <div
              ref={zone}
              aria-labelledby="order-sentence"
              aria-live="polite"
              className={cn(
                "flex min-h-[4.5rem] flex-wrap content-start items-start border-b-2 pb-3",
                letters ? "gap-1" : "gap-2",
                drag?.active && drag.index !== null ? "border-brand" : "border-line",
              )}
              lang="en"
            >
              {picked.length === 0 && !drag?.active && (
                <p className="self-center text-sm text-ink-subtle">{letters ? m.lesson.emptyWord : m.lesson.emptySentence}</p>
              )}
              {placedView}
            </div>
            {/* Space stays reserved so the word bank never jumps under the learner's finger. */}
            <Button
              variant="ghost"
              size="sm"
              className={cn("mt-2", (picked.length === 0 || locked) && "invisible")}
              onClick={() => setPicked([])}
              tabIndex={picked.length === 0 || locked ? -1 : undefined}
            >
              <Undo2 className="size-4" aria-hidden /> {m.lesson.clearSentence}
            </Button>
          </div>
          <div>
            <p id="order-bank" className="sr-only">
              {m.lesson.wordBank}
            </p>
            <ul aria-labelledby="order-bank" className="flex flex-wrap justify-center gap-2" lang="en">
              {tokens.map((t, i) => {
                const used = picked.includes(i);
                const dragging = drag?.active && drag.fromPos === null && drag.token === i;
                return (
                  <li key={i}>
                    <button
                      type="button"
                      disabled={locked || used}
                      {...handlers(i, null)}
                      onClick={click(() => setPicked((p) => [...p, i]))}
                      className={cn(tile, (used || dragging) && "border-dashed bg-surface-sunken text-transparent shadow-none")}
                      aria-label={f(letters ? m.lesson.addLetter : m.lesson.addWord, { word: t })}
                      aria-hidden={used || undefined}
                    >
                      {t}
                    </button>
                  </li>
                );
              })}
            </ul>
          </div>
          {drag?.active && (
            <span
              aria-hidden
              className={cn(tile, "pointer-events-none fixed z-50 -translate-x-1/2 -translate-y-1/2 shadow-card")}
              style={{ left: drag.x, top: drag.y }}
              lang="en"
            >
              {tokens[drag.token]}
            </span>
          )}
        </>
      )}
    </div>
  );
}
