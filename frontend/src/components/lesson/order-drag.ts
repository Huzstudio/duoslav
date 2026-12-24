/** Pointer movement (px) that turns a press on a card into a drag instead of a tap. */
export const DRAG_THRESHOLD = 8;

export type Box = { left: number; right: number; top: number; bottom: number };

/**
 * Where a card dropped at (x, y) goes among cards laid out in wrapping rows (reading order):
 * before the first card on the pointer's row whose centre is to the right, or before the first
 * card of a lower row; otherwise at the end.
 */
export function insertionIndex(boxes: Box[], x: number, y: number): number {
  for (let i = 0; i < boxes.length; i++) {
    const b = boxes[i]!;
    if (y < b.top) return i;
    if (y <= b.bottom && x < (b.left + b.right) / 2) return i;
  }
  return boxes.length;
}

/** Moves a card into the built answer: removes it from `fromPos` (if already placed), then inserts it at `to`. */
export function place(picked: number[], token: number, fromPos: number | null, to: number): number[] {
  const rest = fromPos === null ? [...picked] : picked.filter((_, i) => i !== fromPos);
  const at = Math.max(0, Math.min(to, rest.length));
  return [...rest.slice(0, at), token, ...rest.slice(at)];
}

export function inside(b: Box, x: number, y: number): boolean {
  return x >= b.left && x <= b.right && y >= b.top && y <= b.bottom;
}
