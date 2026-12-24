// Covers the DEVELOPMENT fixture assessor only, so the fixture UI behaves like the documented rules.
// Authoritative assessment and its regression suite belong to the Rust backend.
import { describe, expect, it } from "vitest";
import { assess, type AnswerKey } from "./assess";

const key = (answer: string, type: AnswerKey["type"] = "tr"): AnswerKey => ({ type, answer, options: null, explanation: "" });

describe("fixture assessor: omitted apostrophes", () => {
  it.each([
    ["It's cold.", "its cold"],
    ["I don't know.", "i dont know"],
    ["I'm ready.", "im ready"],
  ])("accepts %s typed as %s with guidance and keeps the submission", (expected, typed) => {
    const a = assess("q", key(expected), typed);
    expect(a.verdict).toBe("accepted_with_guidance");
    expect(a.guidance).toContain("apostrophe");
    expect(a.submitted).toBe(typed);
    expect(a.canonical).toBe(expected);
  });

  it("accepts typographic apostrophes as correct", () => {
    expect(assess("q", key("It's cold."), "It’s cold").verdict).toBe("correct");
  });

  it("does not accept a negation change", () => {
    expect(assess("q", key("It isn't cold."), "its cold").verdict).toBe("incorrect");
  });

  it("keeps possessive its distinct from it's", () => {
    expect(assess("q", key("its", "fill"), "it's").verdict).toBe("incorrect");
  });

  it("does not treat a changed negation word as a typo", () => {
    expect(assess("q", key("I can go."), "I cannot go").verdict).toBe("incorrect");
  });

  it("returns a sample and checklist for open writing instead of a score", () => {
    const a = assess("q", { type: "write", answer: "Hi! How are you?", options: null, explanation: "Kontrol et: selam · soru" }, "Hello there");
    expect(a.verdict).toBe("self_review");
    expect(a.checklist).toEqual(["selam", "soru"]);
  });
});
