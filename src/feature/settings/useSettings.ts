import { useCallback, useEffect, useState } from "react";
import { api } from "../../lib/api";
import type { Settings } from "../../lib/types";

function messageFor(error: unknown): string {
  if (typeof error === "string") return error;
  if (error instanceof Error) return error.message;
  return "Could not load settings.";
}

export interface SettingsController {
  settings: Settings | null;
  error: string | null;
  refresh: () => Promise<void>;
  update: (next: Settings) => Promise<Settings>;
  pickFolder: () => Promise<string | null>;
}

export function useSettings(): SettingsController {
  const [settings, setSettings] = useState<Settings | null>(null);
  const [error, setError] = useState<string | null>(null);

  const refresh = useCallback(async () => {
    try {
      setSettings(await api.settingsGet());
      setError(null);
    } catch (reason) {
      setError(messageFor(reason));
    }
  }, []);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  const update = useCallback(async (next: Settings) => {
    try {
      const saved = await api.settingsUpdate(next);
      setSettings(saved);
      setError(null);
      return saved;
    } catch (reason) {
      setError(messageFor(reason));
      throw reason;
    }
  }, []);

  const pickFolder = useCallback(async () => {
    try {
      return await api.pickDownloadFolder();
    } catch (reason) {
      setError(messageFor(reason));
      return null;
    }
  }, []);

  return { settings, error, refresh, update, pickFolder };
}
