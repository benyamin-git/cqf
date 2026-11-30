import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useState } from "react";
import { api } from "../../lib/api";
import type { CaptureState } from "../../lib/types";

const emptyState: CaptureState = { armed: false, items: [], invalidIds: [] };

export interface CaptureController {
  state: CaptureState;
  error: string | null;
  refresh: () => Promise<void>;
  arm: () => Promise<void>;
  disarm: () => Promise<void>;
  addText: (text: string) => Promise<void>;
  updateUrl: (id: string, url: string) => Promise<void>;
  remove: (id: string) => Promise<void>;
  clear: () => Promise<void>;
  openUrl: (url: string) => Promise<void>;
}

function messageFor(error: unknown): string {
  if (typeof error === "string") return error;
  if (error instanceof Error) return error.message;
  return "Something went wrong.";
}

export function useCapture(): CaptureController {
  const [state, setState] = useState<CaptureState>(emptyState);
  const [error, setError] = useState<string | null>(null);

  const refresh = useCallback(async () => {
    try {
      setState(await api.captureState());
      setError(null);
    } catch (reason) {
      setError(messageFor(reason));
    }
  }, []);

  useEffect(() => {
    let active = true;
    let unlisten: (() => void) | undefined;

    void api
      .captureState()
      .then((next) => {
        if (active) setState(next);
      })
      .catch(() => undefined);

    void listen<CaptureState>("capture://changed", (event) => {
      if (active) setState(event.payload);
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

  const apply = useCallback(async (next: Promise<CaptureState>) => {
    try {
      const value = await next;
      setState(value);
      setError(null);
    } catch (reason) {
      setError(messageFor(reason));
      throw reason;
    }
  }, []);

  const arm = useCallback(async () => {
    await apply(api.captureArm());
  }, [apply]);

  const disarm = useCallback(async () => {
    await apply(api.captureDisarm());
  }, [apply]);

  const addText = useCallback(
    async (text: string) => {
      if (!text.trim()) return;
      await apply(api.captureAddText(text));
    },
    [apply],
  );

  const updateUrl = useCallback(
    async (id: string, url: string) => {
      await apply(api.captureUpdateUrl(id, url));
    },
    [apply],
  );

  const remove = useCallback(
    async (id: string) => {
      await apply(api.captureRemove(id));
    },
    [apply],
  );

  const clear = useCallback(async () => {
    await apply(api.captureClear());
  }, [apply]);

  const openUrl = useCallback(async (url: string) => {
    try {
      await api.openExternalUrl(url);
    } catch (reason) {
      setError(messageFor(reason));
    }
  }, []);

  return {
    state,
    error,
    refresh,
    arm,
    disarm,
    addText,
    updateUrl,
    remove,
    clear,
    openUrl,
  };
}
