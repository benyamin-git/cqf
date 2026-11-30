import { ACCENTS, THEMES } from "../../lib/theme";
import type { Accent, Theme } from "../../lib/types";

const themeLabels: Record<Theme, string> = {
  light: "Light",
  dark: "Dark",
  oled: "OLED",
};

const accentLabels: Record<Accent, string> = {
  blue: "Blue",
  teal: "Teal",
  green: "Green",
  orange: "Orange",
  rose: "Rose",
  violet: "Violet",
};

interface AppearanceSectionProps {
  theme: Theme;
  accent: Accent;
  onThemeChange: (theme: Theme) => void;
  onAccentChange: (accent: Accent) => void;
}

export function AppearanceSection({
  theme,
  accent,
  onThemeChange,
  onAccentChange,
}: AppearanceSectionProps) {
  return (
    <article className="card settings-section" aria-labelledby="appearance-heading">
      <h2 id="appearance-heading">Appearance</h2>
      <div className="settings-section__body">
        <fieldset className="settings-fieldset">
          <legend>Theme</legend>
          <div className="segmented" role="group" aria-label="Theme">
            {THEMES.map((value) => (
              <button
                key={value}
                type="button"
                className={`segmented__item${theme === value ? " is-selected" : ""}`}
                aria-pressed={theme === value}
                onClick={() => onThemeChange(value)}
              >
                {themeLabels[value]}
              </button>
            ))}
          </div>
        </fieldset>

        <fieldset className="settings-fieldset">
          <legend>Accent</legend>
          <div className="accent-options">
            {ACCENTS.map((value) => (
              <button
                key={value}
                type="button"
                className={`accent-option${accent === value ? " is-selected" : ""}`}
                aria-pressed={accent === value}
                onClick={() => onAccentChange(value)}
              >
                <span
                  className={`accent-swatch accent-swatch--${value}`}
                  aria-hidden="true"
                />
                {accentLabels[value]}
              </button>
            ))}
          </div>
        </fieldset>
      </div>
    </article>
  );
}
