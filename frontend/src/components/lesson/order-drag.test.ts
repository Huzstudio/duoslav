import { describe, expect, it } from "vitest";
import { insertionIndex, place } from "./order-drag";

// Two rows of cards: [0][1][2] on top, [3][4] below.
const box = (left: number, top: number) => ({ left, right: left + 40, top, bottom: top + 40 });
const rows = [box(0, 0), box(50, 0), box(100, 0), box(0, 50), box(50, 50)];

describe("drag placement", () => {
  it("finds the slot in reading order across wrapped rows", () => {
    expect(insertionIndex(rows, 5, 20)).toBe(0);
    expect(insertionIndex(rows, 75, 20)).toBe(2);
    expect(insertionIndex(rows, 200, 20)).toBe(3);
    expect(insertionIndex(rows, 10, 70)).toBe(3);
    expect(insertionIndex(rows, 200, 70)).toBe(5);
    expect(insertionIndex([], 0, 0)).toBe(0);
  });

  it("inserts new cards and moves placed ones", () => {
    expect(place([3, 1], 0, null, 1)).toEqual([3, 0, 1]);
    expect(place([3, 1, 2], 2, 2, 0)).toEqual([2, 3, 1]);
    expect(place([3, 1, 2], 3, 0, 2)).toEqual([1, 2, 3]);
    expect(place([3], 4, null, 99)).toEqual([3, 4]);
  });
});
