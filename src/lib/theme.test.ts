import { beforeEach, describe, expect, it } from "vitest";
import { ACCENTS, THEMES, applyTheme, initialTheme } from "./theme";

describe("initialTheme", () => {
  beforeEach(() => localStorage.clear());

  it("uses the stored theme and accent", () => {
    expect(initialTheme("oled", "rose", true)).toEqual({
      theme: "oled",
      accent: "rose",
    });
  });

  it("follows prefers-color-scheme on first run", () => {
    expect(initialTheme(null, null, true).theme).toBe("dark");
    expect(initialTheme(null, null, false).theme).toBe("light");
  });

  it("never auto-selects OLED", () => {
    expect(initialTheme(null, null, true).theme).not.toBe("oled");
  });

  it("falls back to the blue accent", () => {
    expect(initialTheme(null, null, false).accent).toBe("blue");
  });

  it("ignores unknown stored values", () => {
    expect(initialTheme("neon", "pink", false)).toEqual({
      theme: "light",
      accent: "blue",
    });
  });
});

describe("applyTheme", () => {
  beforeEach(() => localStorage.clear());

  it("sets the document attributes and persists the choice", () => {
    applyTheme("dark", "teal");
    expect(document.documentElement.dataset.theme).toBe("dark");
    expect(document.documentElement.dataset.accent).toBe("teal");
    expect(localStorage.getItem("cqf.theme")).toBe("dark");
    expect(localStorage.getItem("cqf.accent")).toBe("teal");
  });

  it("exposes all themes and accents", () => {
    expect(THEMES).toEqual(["light", "dark", "oled"]);
    expect(ACCENTS).toHaveLength(6);
  });
});
