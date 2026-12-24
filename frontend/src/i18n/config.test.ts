import { describe, expect, it } from "vitest";
import { resolveLocale } from "./config";

describe("Duoslav locale selection", () => {
  it("uses the public domain defaults for a new visitor", () => {
    expect(resolveLocale(undefined, "duoslav.ru", "tr")).toBe("ru");
    expect(resolveLocale(undefined, "www.duoslav.com:443", "ru")).toBe("tr");
  });

  it("keeps a saved preference and negotiates language on other hosts", () => {
    expect(resolveLocale("tr", "duoslav.ru", "ru")).toBe("tr");
    expect(resolveLocale(undefined, "preview.example", "en,ru;q=0.8")).toBe("ru");
  });
});
