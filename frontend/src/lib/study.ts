import type { StudyItem } from "./api/types";

/** Localized lesson arrays can be reordered; an index alone must never attach another sentence's meaning. */
export function findStudyItem(items: StudyItem[] | undefined, kind: StudyItem["kind"], index: number, english?: string): StudyItem | undefined {
  const normalized = (text: string) => text.trim().replace(/\s+/g, " ");
  const matches = items?.filter(
    (item) =>
      item.kind === kind &&
      (english === undefined ? item.index === index : [item.en, ...(item.en_aliases ?? [])].some((source) => normalized(source) === normalized(english))),
  );
  return matches?.length === 1 ? matches[0] : undefined;
}
