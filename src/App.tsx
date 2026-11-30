import { useEffect, useRef, useState } from "react";
import type { ReactNode } from "react";
import { Button } from "./components/Button";
import { Dialog } from "./components/Dialog";
import { TopBar } from "./components/TopBar";
import { listen } from "@tauri-apps/api/event";
import { BatchSheet } from "./feature/capture/BatchSheet";
import { useCapture } from "./feature/capture/useCapture";
import { api } from "./lib/api";
import { ACCENTS, THEMES, applyTheme, initialTheme } from "./lib/theme";
import type { Accent, EngineStatus, Theme, UpdateInfo, View } from "./lib/types";
import { CaptureView } from "./views/CaptureView";
import { EngineSetup } from "./views/EngineSetup";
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
  const hadStoredAppearance = useRef(
    localStorage.getItem("cqf.theme") !== null ||
      localStorage.getItem("cqf.accent") !== null,
  );
  const settingsReady = useRef(false);
  const [batchOpen, setBatchOpen] = useState(false);
  const [engine, setEngine] = useState<EngineStatus | null>(null);
  const [update, setUpdate] = useState<UpdateInfo | null>(null);
  const [updateOpen, setUpdateOpen] = useState(false);
  const [installing, setInstalling] = useState(false);
  const [updateError, setUpdateError] = useState<string | null>(null);

  useEffect(() => {
    applyTheme(theme, accent);
  }, [theme, accent]);

  useEffect(() => {
    let active = true;
    void api
      .settingsGet()
      .then((settings) => {
        if (!active) return;
        settingsReady.current = true;
        if (hadStoredAppearance.current) {
          setTheme(settings.theme);
          setAccent(settings.accent);
        } else {
          void api
            .settingsUpdate({
              ...settings,
              theme: initial.theme,
              accent: initial.accent,
            })
            .catch(() => undefined);
        }
      })
      .catch(() => undefined);
    return () => {
      active = false;
    };
  }, [initial]);

  useEffect(() => {
    if (!settingsReady.current) return;
    let active = true;
    void api
      .settingsGet()
      .then((settings) => {
        if (active) {
          return api.settingsUpdate({ ...settings, theme, accent });
        }
      })
      .catch(() => undefined);
    return () => {
      active = false;
    };
  }, [theme, accent]);

  useEffect(() => {
    let active = true;
    let unlisten: (() => void) | undefined;
    void api
      .engineStatus()
      .then((status) => {
        if (active) setEngine(status);
      })
      .catch(() => undefined);
    void listen<EngineStatus>("engine://status", (event) => {
      if (active) setEngine(event.payload);
    })
      .then((stop) => {
        if (active) unlisten = stop;
        else stop();
      })
      .catch(() => undefined);
    return () => {
      active = false;
      unlisten?.();
    };
  }, []);

  useEffect(() => {
    let active = true;
    let unlisten: (() => void) | undefined;
    void listen<UpdateInfo>("update://available", (event) => {
      if (active) setUpdate(event.payload);
    })
      .then((stop) => {
        if (active) unlisten = stop;
        else stop();
      })
      .catch(() => undefined);
    void api
      .pendingUpdate()
      .then((available) => {
        if (active && available) setUpdate(available);
      })
      .catch(() => undefined);
    return () => {
      active = false;
      unlisten?.();
    };
  }, []);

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

  if (engine?.state === "missing") {
    return <EngineSetup status={engine} />;
  }

  const views: Record<View, ReactNode> = {
    queue: <QueueView />,
    capture: (
      <CaptureView capture={capture} onAccept={() => setBatchOpen(true)} />
    ),
    settings: (
      <SettingsView
        theme={theme}
        accent={accent}
        onThemeChange={setTheme}
        onAccentChange={setAccent}
      />
    ),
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
        updateVersion={update?.version}
        onUpdateClick={() => {
          setUpdateOpen(true);
          setUpdateError(null);
        }}
      />
      <main className="app__content">{views[view]}</main>
      <Dialog
        open={updateOpen}
        onClose={() => {
          if (!installing) setUpdateOpen(false);
        }}
        title={update ? `Update v${update.version}` : "Update"}
        actions={
          <>
            <Button
              variant="text"
              onClick={() => setUpdateOpen(false)}
              disabled={installing}
            >
              Later
            </Button>
            <Button
              onClick={() => {
                setInstalling(true);
                setUpdateError(null);
                void api
                  .installUpdate()
                  .catch((reason: unknown) => {
                    setUpdateError(
                      typeof reason === "string"
                        ? reason
                        : "The update could not be installed.",
                    );
                  })
                  .finally(() => setInstalling(false));
              }}
              disabled={installing}
            >
              {installing ? "Installing…" : "Install"}
            </Button>
          </>
        }
      >
        <p className="update-notes">
          {update?.notes?.trim()
            ? update.notes
            : "No release notes were provided for this update."}
        </p>
        {updateError ? (
          <p className="form-error" role="alert">
            {updateError}
          </p>
        ) : null}
      </Dialog>
      <BatchSheet
        open={batchOpen}
        itemCount={capture.state.items.length}
        onClose={() => setBatchOpen(false)}
        onDone={() => {
          setBatchOpen(false);
          setView("queue");
          void capture.refresh();
        }}
      />
    </div>
  );
}
