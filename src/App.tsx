import { useEffect, useRef, useState } from "react";
import type { ReactNode } from "react";
import { TopBar } from "./components/TopBar";
import { useCapture } from "./feature/capture/useCapture";
import { ACCENTS, THEMES, applyTheme, initialTheme } from "./lib/theme";
import type { Accent, Theme, View } from "./lib/types";
import { CaptureView } from "./views/CaptureView";
import { QueueView } from "./views/QueueView";
import { SettingsView } from "./views/SettingsView";

export default function App() {
  const prefersDark =
    typeof window.matchMedia === "function" &&
    window.matchMedia("(prefers-color-scheme: dark)").matches;

  const [initial] = useState(() =>
    initialTheme(
      localStorage.getItem("cqf.theme"),
      localStorage.getItem("cqf.accent"),
      prefersDark,
    ),
  );
  const [theme, setTheme] = useState<Theme>(initial.theme);
  const [accent, setAccent] = useState<Accent>(initial.accent);
  const [view, setView] = useState<View>("queue");
  const capture = useCapture();
  const restoredCapture = useRef(false);

  useEffect(() => {
    applyTheme(theme, accent);
  }, [theme, accent]);

  useEffect(() => {
    if (!restoredCapture.current && capture.state.items.length > 0) {
      restoredCapture.current = true;
      setView("capture");
    }
  }, [capture.state.items.length]);

  const cycleTheme = () => {
    const next = THEMES[(THEMES.indexOf(theme) + 1) % THEMES.length];
    setTheme(next);
  };

  const cycleAccent = () => {
    const next = ACCENTS[(ACCENTS.indexOf(accent) + 1) % ACCENTS.length];
    setAccent(next);
  };

  const toggleCapture = async () => {
    if (capture.state.armed) {
      await capture.disarm().catch(() => undefined);
      setView("capture");
    } else {
      await capture.arm().catch(() => undefined);
      setView("capture");
    }
  };

  const views: Record<View, ReactNode> = {
    queue: <QueueView />,
    capture: (
      <CaptureView capture={capture} onAccept={() => undefined} />
    ),
    settings: <SettingsView />,
  };

  return (
    <div className="app">
      <TopBar
        view={view}
        onViewChange={setView}
        theme={theme}
        accent={accent}
        onCycleTheme={cycleTheme}
        onCycleAccent={cycleAccent}
        captureArmed={capture.state.armed}
        captureCount={capture.state.items.length}
        onToggleCapture={() => {
          void toggleCapture();
        }}
      />
      <main className="app__content">{views[view]}</main>
    </div>
  );
}
