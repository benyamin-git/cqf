import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useState } from "react";
import { api } from "../../lib/api";
import type { QueueSnapshot } from "../../lib/types";

function messageFor(error: unknown): string {
  if (typeof error === "string") return error;
  if (error instanceof Error) return error.message;
  return "Something went wrong.";
}

export interface QueueController {
  snapshot: QueueSnapshot | null;
  error: string | null;
  pending: Set<string>;
  refresh: () => Promise<void>;
  pause: (gid: string) => Promise<void>;
  resume: (gid: string) => Promise<void>;
  cancel: (gid: string) => Promise<void>;
  pauseAll: () => Promise<void>;
  resumeAll: () => Promise<void>;
  retry: (id: string) => Promise<void>;
  clearCompleted: () => Promise<void>;
  openFile: (path: string) => Promise<void>;
  openFolder: (path: string) => Promise<void>;
}

export function useQueue(): QueueController {
  const [snapshot, setSnapshot] = useState<QueueSnapshot | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [pending, setPending] = useState<Set<string>>(new Set());

  const refresh = useCallback(async () => {
    try {
      setSnapshot(await api.queueSnapshot());
      setError(null);
    } catch (reason) {
      setError(messageFor(reason));
    }
  }, []);

  useEffect(() => {
    let active = true;
    let unlisten: (() => void) | undefined;

    void api
      .queueSnapshot()
      .then((next) => {
        if (active) setSnapshot(next);
      })
      .catch(() => undefined);

    void listen<QueueSnapshot>("queue://changed", (event) => {
      if (active) setSnapshot(event.payload);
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

  const run = useCallback(
    async (key: string, action: () => Promise<void>) => {
      setPending((current) => new Set(current).add(key));
      setError(null);
      try {
        await action();
        await refresh();
      } catch (reason) {
        setError(messageFor(reason));
      } finally {
        setPending((current) => {
          const next = new Set(current);
          next.delete(key);
          return next;
        });
      }
    },
    [refresh],
  );

  const pause = useCallback(
    (gid: string) => run(gid, () => api.queuePause(gid)),
    [run],
  );
  const resume = useCallback(
    (gid: string) => run(gid, () => api.queueResume(gid)),
    [run],
  );
  const cancel = useCallback(
    (gid: string) => run(gid, () => api.queueCancel(gid)),
    [run],
  );
  const pauseAll = useCallback(
    () => run("all", () => api.queuePauseAll()),
    [run],
  );
  const resumeAll = useCallback(
    () => run("all", () => api.queueResumeAll()),
    [run],
  );
  const retry = useCallback(
    (id: string) => run(id, () => api.queueRetry(id)),
    [run],
  );
  const clearCompleted = useCallback(
    () => run("history", () => api.queueClearCompleted()),
    [run],
  );
  const openFile = useCallback(async (path: string) => {
    try {
      await api.openDownloadPath(path, false);
    } catch (reason) {
      setError(messageFor(reason));
    }
  }, []);
  const openFolder = useCallback(async (path: string) => {
    try {
      await api.openDownloadPath(path, true);
    } catch (reason) {
      setError(messageFor(reason));
    }
  }, []);

  return {
    snapshot,
    error,
    pending,
    refresh,
    pause,
    resume,
    cancel,
    pauseAll,
    resumeAll,
    retry,
    clearCompleted,
    openFile,
    openFolder,
  };
}
