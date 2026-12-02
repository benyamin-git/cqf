import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

export const ACCENTS = ["blue", "teal", "green", "orange", "rose", "violet"];
export const THEMES = ["light", "dark", "oled"];

export const ROLES = [
  "primary",
  "on-primary",
  "primary-container",
  "on-primary-container",
  "surface-tint",
  "inverse-primary",
  "secondary",
  "on-secondary",
  "secondary-container",
  "on-secondary-container",
  "tertiary",
  "on-tertiary",
  "tertiary-container",
  "on-tertiary-container",
  "background",
  "surface",
  "surface-container-lowest",
  "surface-container-low",
  "surface-container",
  "surface-container-high",
  "surface-container-highest",
  "on-surface",
  "outline",
  "profit",
  "loss",
  "warning",
  "scrim",
];

const SEEDS = {
  blue: { hue: 255, chroma: 0.21 },
  teal: { hue: 195, chroma: 0.16 },
  green: { hue: 145, chroma: 0.19 },
  orange: { hue: 45, chroma: 0.21 },
  rose: { hue: 15, chroma: 0.21 },
  violet: { hue: 300, chroma: 0.2 },
};

const STATUS = {
  light: { profit: "#146c2e", loss: "#b3261e", warning: "#7a5900" },
  dark: { profit: "#6dd58c", loss: "#f2b8b5", warning: "#ffdf9e" },
  oled: { profit: "#6dd58c", loss: "#ffb4ab", warning: "#ffdf9e" },
};

const NEUTRALS = {
  light: {
    background: "#fffbfe",
    onSurface: "#1c1b1f",
    outline: "#79747e",
    containers: ["#ffffff", "#e6e0e9"],
  },
  dark: {
    background: "#1c1b1f",
    onSurface: "#e6e1e5",
    outline: "#938f99",
    containers: ["#0f0d13", "#36343b"],
  },
  oled: {
    background: "#000000",
    onSurface: "#e8e6ea",
    outline: "#6f6a74",
    containers: ["#000000", "#0a0a0b", "#101012", "#17171a", "#1f1f23"],
  },
};

function clamp(value, min, max) {
  return Math.min(max, Math.max(min, value));
}

function linearToSrgb(value) {
  const c = clamp(value, 0, 1);
  return c <= 0.0031308 ? 12.92 * c : 1.055 * c ** (1 / 2.4) - 0.055;
}

function oklchToLinearSrgb(L, C, hue) {
  const radians = (hue * Math.PI) / 180;
  const a = C * Math.cos(radians);
  const b = C * Math.sin(radians);

  const l_ = L + 0.3963377774 * a + 0.2158037573 * b;
  const m_ = L - 0.1055613458 * a - 0.0638541728 * b;
  const s_ = L - 0.0894841775 * a - 1.291485548 * b;

  const l = l_ ** 3;
  const m = m_ ** 3;
  const s = s_ ** 3;

  return [
    4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
    -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
    -0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s,
  ];
}

function inGamut(rgb) {
  return rgb.every((channel) => channel >= -1e-7 && channel <= 1 + 1e-7);
}

function oklchToHex(L, C, hue) {
  let chroma = C;
  let rgb = oklchToLinearSrgb(L, chroma, hue);

  while (!inGamut(rgb) && chroma > 1e-9) {
    chroma /= 2;
    rgb = oklchToLinearSrgb(L, chroma, hue);
  }

  return `#${rgb
    .map((channel) => Math.round(linearToSrgb(channel) * 255).toString(16).padStart(2, "0"))
    .join("")}`;
}

function hexToOklch(hex) {
  const value = Number.parseInt(hex.slice(1), 16);
  const r = ((value >> 16) & 255) / 255;
  const g = ((value >> 8) & 255) / 255;
  const b = (value & 255) / 255;

  const toLinear = (c) =>
    c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;

  const lr = toLinear(r);
  const lg = toLinear(g);
  const lb = toLinear(b);

  const l = 0.4122214708 * lr + 0.5363325363 * lg + 0.0514459929 * lb;
  const m = 0.2119034982 * lr + 0.6806995451 * lg + 0.1073969566 * lb;
  const s = 0.0883024619 * lr + 0.2817188376 * lg + 0.6299787005 * lb;

  const l_ = Math.cbrt(l);
  const m_ = Math.cbrt(m);
  const s_ = Math.cbrt(s);

  const L = 0.2104542553 * l_ + 0.793617785 * m_ - 0.0040720468 * s_;
  const a = 1.9779984951 * l_ - 2.428592205 * m_ + 0.4505937099 * s_;
  const b2 = 0.0259040371 * l_ + 0.7827717662 * m_ - 0.808675766 * s_;

  return { L, C: Math.hypot(a, b2) };
}

function tint(hex, hue) {
  const { L, C } = hexToOklch(hex);
  return oklchToHex(L, C, hue);
}

function containerLadder(theme, hue) {
  if (theme === "oled") {
    return [
      "surface-container-lowest",
      "surface-container-low",
      "surface-container",
      "surface-container-high",
      "surface-container-highest",
    ].map((role, index) => [role, NEUTRALS.oled.containers[index]]);
  }

  const [start, end] = NEUTRALS[theme].containers.map((hex) => hexToOklch(hex));
  const roles = [
    "surface-container-lowest",
    "surface-container-low",
    "surface-container",
    "surface-container-high",
    "surface-container-highest",
  ];

  return roles.map((role, index) => {
    const t = index / (roles.length - 1);
    const L = start.L + (end.L - start.L) * t;
    const C = start.C + (end.C - start.C) * t;
    return [role, oklchToHex(L, C, hue)];
  });
}

export function generateTokens(accent, theme) {
  const seed = SEEDS[accent];
  const { hue, chroma } = seed;
  const dark = theme !== "light";
  const tokens = {};

  if (dark) {
    tokens.primary = oklchToHex(0.74, chroma, hue);
    tokens["on-primary"] = oklchToHex(0.325, chroma * 1.04, hue);
    tokens["primary-container"] = oklchToHex(0.41, chroma * 1.02, hue);
    tokens["on-primary-container"] = oklchToHex(0.918, chroma * 0.36, hue);
    tokens["surface-tint"] = tokens.primary;
    tokens["inverse-primary"] = oklchToHex(0.4955, chroma, hue);

    tokens.secondary = oklchToHex(0.8303, chroma * 0.28 * 1.04, hue);
    tokens["on-secondary"] = oklchToHex(0.3124, chroma * 0.28 * 1.01, hue);
    tokens["secondary-container"] = oklchToHex(0.4005, chroma * 0.28 * 0.95, hue);
    tokens["on-secondary-container"] = oklchToHex(0.9163, chroma * 0.28 * 1.02, hue);

    tokens.tertiary = oklchToHex(0.8367, chroma * 0.46 * 1.1, hue + 60);
    tokens["on-tertiary"] = oklchToHex(0.3171, chroma * 0.46 * 0.94, hue + 60);
    tokens["tertiary-container"] = oklchToHex(0.4044, chroma * 0.46 * 0.98, hue + 60);
    tokens["on-tertiary-container"] = oklchToHex(0.9184, chroma * 0.46 * 0.76, hue + 60);
  } else {
    tokens.primary = oklchToHex(0.4955, chroma, hue);
    tokens["on-primary"] = oklchToHex(1.0, 0, hue);
    tokens["primary-container"] = oklchToHex(0.918, chroma * 0.36, hue);
    tokens["on-primary-container"] = oklchToHex(0.24, chroma * 1.05, hue);
    tokens["surface-tint"] = tokens.primary;
    tokens["inverse-primary"] = oklchToHex(0.835, chroma * 0.72, hue);

    tokens.secondary = oklchToHex(0.4859, chroma * 0.28, hue);
    tokens["on-secondary"] = oklchToHex(1.0, 0, hue);
    tokens["secondary-container"] = oklchToHex(0.9163, chroma * 0.28 * 1.02, hue);
    tokens["on-secondary-container"] = oklchToHex(0.2272, chroma * 0.28 * 0.97, hue);

    tokens.tertiary = oklchToHex(0.4904, chroma * 0.46, hue + 60);
    tokens["on-tertiary"] = oklchToHex(1.0, 0, hue + 60);
    tokens["tertiary-container"] = oklchToHex(0.9184, chroma * 0.46 * 0.76, hue + 60);
    tokens["on-tertiary-container"] = oklchToHex(0.2323, chroma * 0.46 * 0.9, hue + 60);
  }

  tokens.background = tint(NEUTRALS[theme].background, hue);
  tokens.surface = tokens.background;
  tokens["on-surface"] = tint(NEUTRALS[theme].onSurface, hue);
  tokens.outline = tint(NEUTRALS[theme].outline, hue);

  for (const [role, value] of containerLadder(theme, hue)) {
    tokens[role] = value;
  }

  Object.assign(tokens, STATUS[theme]);
  tokens.scrim = "#000000";
  return tokens;
}

function renderCss() {
  const blocks = [];
  blocks.push("/* Generated by scripts/tokens.mjs. Do not edit by hand. */");

  for (const theme of THEMES) {
    for (const accent of ACCENTS) {
      const tokens = generateTokens(accent, theme);
      const selector =
        theme === "light" && accent === "blue"
          ? `:root,\n[data-theme="light"][data-accent="blue"]`
          : `[data-theme="${theme}"][data-accent="${accent}"]`;
      const declarations = ROLES.map(
        (role) => `  --color-${role}: ${tokens[role]};`,
      ).join("\n");
      blocks.push(`${selector} {\n${declarations}\n}`);
    }
  }

  const swatchTokens = (theme) =>
    ACCENTS.map(
      (accent) =>
        `  --color-accent-${accent}: ${generateTokens(accent, theme).primary};`,
    ).join("\n");

  blocks.push(`:root,\n[data-theme="light"] {\n${swatchTokens("light")}\n}`);
  blocks.push(
    `[data-theme="dark"],\n[data-theme="oled"] {\n${swatchTokens("dark")}\n}`,
  );
  blocks.push(`:root {\n  color-scheme: light;\n}`);
  blocks.push(`[data-theme="light"] {\n  color-scheme: light;\n}`);
  blocks.push(`[data-theme="dark"],\n[data-theme="oled"] {\n  color-scheme: dark;\n}`);

  return `${blocks.join("\n\n")}\n`;
}

const isMain =
  process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1];

if (isMain) {
  const output = new URL("../src/styles/tokens.css", import.meta.url);
  const css = renderCss();

  if (process.argv.includes("--check")) {
    const current = existsSync(output) ? readFileSync(output, "utf8") : "";
    if (current !== css) {
      console.error("src/styles/tokens.css is stale; run `npm run tokens`.");
      process.exit(1);
    }
    console.log("src/styles/tokens.css is up to date.");
  } else {
    writeFileSync(output, css);
    console.log("wrote src/styles/tokens.css");
  }
}
