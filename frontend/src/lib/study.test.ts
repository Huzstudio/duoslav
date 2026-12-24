import { expect, it } from "vitest";
import type { StudyItem } from "./api/types";
import { findStudyItem } from "./study";

it("keeps translations attached to their English source after localized examples are reordered", () => {
  const items = [
    { kind: "example", index: 0, en: "Good morning.", id: "morning" },
    { kind: "example", index: 1, en: "Good evening.", id: "evening" },
  ] as StudyItem[];
  expect(findStudyItem(items, "example", 0, "Good evening.")?.id).toBe("evening");
  expect(findStudyItem(items, "example", 1, "Good morning.")?.id).toBe("morning");
  expect(findStudyItem(items, "example", 0, "A new sentence.")).toBeUndefined();
  const annotated = { ...items[0]!, en: "which (cümle)", en_aliases: ["which (о всём предложении)"] };
  expect(findStudyItem([annotated], "example", 8, "which (о всём предложении)")).toBe(annotated);
  expect(findStudyItem([...items, items[0]!], "example", 0, "Good morning.")).toBeUndefined();
});
