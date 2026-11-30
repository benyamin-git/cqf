export const THEMES = ["light", "dark", "oled"] as const;
export type Theme = (typeof THEMES)[number];

export const ACCENTS = ["blue", "teal", "green", "orange", "rose", "violet"] as const;
export type Accent = (typeof ACCENTS)[number];

function isTheme(value: string | null): value is Theme {
  return value !== null && (THEMES as readonly string[]).includes(value);
}

function isAccent(value: string | null): value is Accent {
  return value !== null && (ACCENTS as readonly string[]).includes(value);
}

export function initialTheme(
  storedTheme: string | null,
  storedAccent: string | null,
  prefersDark: boolean,
): { theme: Theme; accent: Accent } {
  return {
    theme: isTheme(storedTheme) ? storedTheme : prefersDark ? "dark" : "light",
    accent: isAccent(storedAccent) ? storedAccent : "blue",
  };
}

export function applyTheme(theme: Theme, accent: Accent): void {
  const root = document.documentElement;
  root.dataset.theme = theme;
  root.dataset.accent = accent;
  root.style.colorScheme = theme === "light" ? "light" : "dark";
  localStorage.setItem("cqf.theme", theme);
  localStorage.setItem("cqf.accent", accent);
}
