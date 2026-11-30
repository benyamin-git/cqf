import { Contrast, Link2, Moon, Settings, Sun } from "lucide-react";
import { Button } from "./Button";
import type { Accent, Theme, View } from "../lib/types";
import { IconButton } from "./IconButton";

interface TopBarProps {
  view: View;
  onViewChange: (view: View) => void;
  theme: Theme;
  accent: Accent;
  onCycleTheme: () => void;
  onCycleAccent: () => void;
  captureArmed: boolean;
  captureCount: number;
  onToggleCapture: () => void;
  updateVersion?: string;
  onUpdateClick?: () => void;
}

const themeLabels: Record<Theme, string> = {
  light: "Light",
  dark: "Dark",
  oled: "OLED",
};

export function TopBar({
  view,
  onViewChange,
  theme,
  accent,
  onCycleTheme,
  onCycleAccent,
  captureArmed,
  captureCount,
  onToggleCapture,
  updateVersion,
  onUpdateClick,
}: TopBarProps) {
  const themeIcon =
    theme === "light" ? (
      <Sun size={18} />
    ) : theme === "dark" ? (
      <Moon size={18} />
    ) : (
      <Contrast size={18} />
    );

  return (
    <header className="topbar">
      <div className="topbar__brand">CQF</div>
      <nav className="topbar__nav" aria-label="Primary">
        {(["queue", "capture"] as const).map((item) => (
          <button
            key={item}
            type="button"
            className={`nav-btn${view === item ? " is-active" : ""}`}
            aria-current={view === item ? "page" : undefined}
            onClick={() => onViewChange(item)}
          >
            {item === "queue" ? "Queue" : "Capture"}
          </button>
        ))}
      </nav>
      <div className="topbar__actions">
        {updateVersion && onUpdateClick ? (
          <button type="button" className="update-chip" onClick={onUpdateClick}>
            Update v{updateVersion}
          </button>
        ) : null}
        <Button
          variant={captureArmed ? "filled" : "text"}
          className="topbar__capture"
          aria-label={captureArmed ? "Stop capturing" : "Start capturing"}
          aria-pressed={captureArmed}
          icon={<Link2 size={16} />}
          onClick={onToggleCapture}
        >
          Capture
          {captureArmed ? (
            <span className="topbar__capture-count" aria-hidden="true">
              {captureCount}
            </span>
          ) : null}
        </Button>
        <IconButton
          label={`Theme: ${themeLabels[theme]}. Switch theme`}
          onClick={onCycleTheme}
        >
          {themeIcon}
        </IconButton>
        <IconButton
          label={`Accent: ${accent}. Switch accent`}
          onClick={onCycleAccent}
        >
          <span className="accent-dot" aria-hidden="true" />
        </IconButton>
        <IconButton label="Settings" onClick={() => onViewChange("settings")}>
          <Settings size={18} />
        </IconButton>
      </div>
    </header>
  );
}
