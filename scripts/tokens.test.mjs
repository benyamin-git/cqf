import test from "node:test";
import assert from "node:assert/strict";
import { ACCENTS, ROLES, THEMES, generateTokens } from "./tokens.mjs";

const documented = {
  blue: { light: "#35639c", dark: "#7daeec" },
  teal: { light: "#127070", dark: "#69bbba" },
  green: { light: "#3c703f", dark: "#4bc957" },
  orange: { light: "#924c2b", dark: "#e29572" },
  rose: { light: "#94464e", dark: "#e58f95" },
  violet: { light: "#7638c0", dark: "#b49ce1" },
};

test("documented primary colors match the house style exactly", () => {
  for (const accent of ACCENTS) {
    assert.equal(
      generateTokens(accent, "light").primary,
      documented[accent].light,
      `${accent} light primary`,
    );
    assert.equal(
      generateTokens(accent, "dark").primary,
      documented[accent].dark,
      `${accent} dark primary`,
    );
  }
});

test("every accent and theme defines every role", () => {
  for (const theme of THEMES) {
    for (const accent of ACCENTS) {
      const tokens = generateTokens(accent, theme);
      for (const role of ROLES) {
        assert.match(tokens[role], /^#[0-9a-f]{6}$/, `${theme}/${accent}/${role}`);
      }
    }
  }
});

test("OLED and dark primaries are identical", () => {
  for (const accent of ACCENTS) {
    assert.equal(
      generateTokens(accent, "oled").primary,
      generateTokens(accent, "dark").primary,
    );
  }
});
