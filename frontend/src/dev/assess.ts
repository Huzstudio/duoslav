/**
 * DEVELOPMENT FIXTURES ONLY. Approximates the documented assessment rules so the
 * lesson UI can be exercised before the Rust backend exists. The backend's
 * assessment module is authoritative; this file is never bundled in production.
 */
import type { Assessment, GuidanceKind, QuestionType } from "@/lib/api/types";

export type AnswerKey = { type: QuestionType; answer: string; options: string[] | null; explanation: string };

const CONTRACTIONS: Record<string, string> = {
  "i'm": "i am",
  "you're": "you are",
  "we're": "we are",
  "they're": "they are",
  "he's": "he is",
  "she's": "she is",
  "it's": "it is",
  "that's": "that is",
  "there's": "there is",
  "what's": "what is",
  "where's": "where is",
  "who's": "who is",
  "isn't": "is not",
  "aren't": "are not",
  "wasn't": "was not",
  "weren't": "were not",
  "don't": "do not",
  "doesn't": "does not",
  "didn't": "did not",
  "can't": "cannot",
  "couldn't": "could not",
  "won't": "will not",
  "wouldn't": "would not",
  "shouldn't": "should not",
  "haven't": "have not",
  "hasn't": "has not",
  "hadn't": "had not",
  "i've": "i have",
  "you've": "you have",
  "we've": "we have",
  "they've": "they have",
  "i'll": "i will",
  "you'll": "you will",
  "he'll": "he will",
  "she'll": "she will",
  "we'll": "we will",
  "they'll": "they will",
  "i'd": "i would",
  "let's": "let us",
};
const PROTECTED = new Set(["not", "no", "never", "nothing", "nobody", "none", "cannot"]);

const unify = (s: string) => s.replace(/[‘’ʼ`´]/g, "'").replace(/[—–]/g, " ");
function normalize(s: string) {
  return unify(s)
    .toLowerCase()
    .replace(/[.,!?;:"()“”…]/g, " ")
    .replace(/\s+/g, " ")
    .trim();
}
const expand = (s: string) =>
  s
    .split(" ")
    .map((w) => CONTRACTIONS[w] ?? w)
    .join(" ");
const dropApostrophes = (s: string) => s.replace(/'/g, "");
const alternatives = (answer: string) =>
  answer
    .split(" / ")
    .map((a) => a.trim())
    .filter(Boolean);

function editDistance(a: string, b: string) {
  const dp = Array.from({ length: b.length + 1 }, (_, i) => i);
  for (let i = 1; i <= a.length; i++) {
    let prev = dp[0]!;
    dp[0] = i;
    for (let j = 1; j <= b.length; j++) {
      const tmp = dp[j]!;
      dp[j] = Math.min(dp[j]! + 1, dp[j - 1]! + 1, prev + (a[i - 1] === b[j - 1] ? 0 : 1));
      prev = tmp;
    }
  }
  return dp[b.length]!;
}

/** One minor typo in one long-enough word; never in negation words or numbers. */
function isMinorTypo(sub: string, exp: string) {
  const a = sub.split(" ");
  const b = exp.split(" ");
  if (a.length !== b.length) return false;
  let diffs = 0;
  for (let i = 0; i < a.length; i++) {
    if (a[i] === b[i]) continue;
    const x = a[i]!;
    const y = b[i]!;
    if (++diffs > 1 || y.length < 5 || PROTECTED.has(y) || PROTECTED.has(x) || /\d/.test(x + y) || y.endsWith("n't")) return false;
    if (editDistance(x, y) > 1) return false;
  }
  return diffs === 1;
}

export function assess(questionId: string, key: AnswerKey, submitted: string): Assessment {
  const alts = alternatives(key.answer);
  const base: Assessment = {
    questionId,
    verdict: "incorrect",
    submitted,
    canonical: alts[0] ?? null,
    acceptedAnswers: alts,
    explanation: key.explanation || null,
    guidance: [],
  };
  if (key.type === "write") {
    const checklist = key.explanation
      .replace(/^Kontrol et:\s*/i, "")
      .split("·")
      .map((s) => s.trim())
      .filter(Boolean);
    return { ...base, verdict: "self_review", canonical: null, sample: key.answer, checklist, explanation: null };
  }
  const sub = normalize(submitted);
  if (!sub) return base;
  for (const alt of alts) {
    const exp = normalize(alt);
    const guidance: GuidanceKind[] = [];
    if (sub === exp || expand(sub) === expand(exp)) {
      if (unify(submitted).trim() !== alt && submitted.trim().toLowerCase() === alt.toLowerCase()) guidance.push("capitalization");
      return { ...base, verdict: "correct", canonical: alt, guidance };
    }
    // Omitted apostrophes: compare against the EXPECTED answer with its apostrophes removed.
    // The submission is never rewritten, so a submitted "it's" still differs from an expected "its".
    if (exp.includes("'") && sub === dropApostrophes(exp)) {
      return { ...base, verdict: "accepted_with_guidance", canonical: alt, guidance: ["apostrophe"] };
    }
    if (key.type !== "mc" && key.type !== "meaning" && isMinorTypo(sub, exp)) {
      return { ...base, verdict: "accepted_with_guidance", canonical: alt, guidance: ["typo"] };
    }
  }
  return base;
}
