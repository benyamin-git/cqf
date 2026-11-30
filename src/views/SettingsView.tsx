import { Button } from "../components/Button";
import { EmptyState } from "../components/EmptyState";
import { AppearanceSection } from "../feature/settings/AppearanceSection";
import { DownloadsSection } from "../feature/settings/DownloadsSection";
import { EngineSection } from "../feature/settings/EngineSection";
import { useSettings } from "../feature/settings/useSettings";
import { api } from "../lib/api";
import type { Accent, Theme } from "../lib/types";

interface SettingsViewProps {
  theme: Theme;
  accent: Accent;
  onThemeChange: (theme: Theme) => void;
  onAccentChange: (accent: Accent) => void;
}

export function SettingsView({
  theme,
  accent,
  onThemeChange,
  onAccentChange,
}: SettingsViewProps) {
  const controller = useSettings();
  const settings = controller.settings;

  const changeTheme = async (next: Theme) => {
    onThemeChange(next);
    if (settings) {
      await controller.update({ ...settings, theme: next }).catch(() => undefined);
    }
  };

  const changeAccent = async (next: Accent) => {
    onAccentChange(next);
    if (settings) {
      await controller.update({ ...settings, accent: next }).catch(() => undefined);
    }
  };

  const toggleUpdates = async (enabled: boolean) => {
    if (!settings) return;
    await controller
      .update({ ...settings, updatesEnabled: enabled })
      .catch(() => undefined);
  };

  return (
    <section className="view" aria-labelledby="settings-heading">
      <header className="view__header">
        <div>
          <h1 id="settings-heading">Settings</h1>
          <p className="view__subtle">
            Appearance, download defaults, and the aria2 engine.
          </p>
        </div>
      </header>

      {controller.error ? (
        <p className="form-error" role="alert">
          {controller.error}
        </p>
      ) : null}

      {!settings ? (
        <EmptyState title="Loading settings" description="Reading your saved preferences." />
      ) : (
        <div className="settings-grid">
          <AppearanceSection
            theme={theme}
            accent={accent}
            onThemeChange={(next) => void changeTheme(next)}
            onAccentChange={(next) => void changeAccent(next)}
          />
          <DownloadsSection
            settings={settings}
            onSave={async (next) => {
              await controller.update(next);
            }}
            onPickFolder={controller.pickFolder}
          />
          <EngineSection />
          <article className="card settings-section" aria-labelledby="about-heading">
            <h2 id="about-heading">About</h2>
            <div className="settings-section__body">
              <dl className="settings-facts">
                <div>
                  <dt>Version</dt>
                  <dd>CQF {__CQF_VERSION__}</dd>
                </div>
                <div>
                  <dt>License</dt>
                  <dd>GPL-3.0-only</dd>
                </div>
                <div>
                  <dt>Engine</dt>
                  <dd>aria2</dd>
                </div>
              </dl>
              <p className="settings-version">
                CQF is a clipboard-first download manager. Downloads are handled
                by aria2, which is distributed under GPLv2.
              </p>
              <div className="settings-section__actions">
                <Button
                  variant="text"
                  onClick={() => {
                    void api.openExternalUrl("https://github.com/aria2/aria2");
                  }}
                >
                  aria2 source
                </Button>
              </div>
            </div>
          </article>
          <article className="card settings-section" aria-labelledby="updates-heading">
            <h2 id="updates-heading">Updates</h2>
            <div className="settings-section__body">
              <label className="checkbox-row">
                <input
                  type="checkbox"
                  checked={settings.updatesEnabled}
                  onChange={(event) => void toggleUpdates(event.target.checked)}
                />
                Check for updates automatically
              </label>
              <p className="settings-version">CQF v{__CQF_VERSION__}</p>
            </div>
          </article>
        </div>
      )}
    </section>
  );
}
