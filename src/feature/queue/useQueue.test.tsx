import { act, renderHook, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { api } from "../../lib/api";
import type { QueueSnapshot } from "../../lib/types";
import { useQueue } from "./useQueue";

vi.mock("../../lib/api", () => ({
  api: {
    queueSnapshot: vi.fn(),
    queuePause: vi.fn(),
    queueResume: vi.fn(),
    queueCancel: vi.fn(),
    queuePauseAll: vi.fn(),
    queueResumeAll: vi.fn(),
    queueRetry: vi.fn(),
    queueClearCompleted: vi.fn(),
    openDownloadPath: vi.fn(),
  },
}));

vi.mock("@tauri-apps/api/event", () => ({
  listen: vi.fn(async () => () => undefined),
}));

const snapshot: QueueSnapshot = {
  active: [],
  waiting: [],
  completed: [],
  totals: { active: 0, waiting: 0, downSpeedBps: 0 },
};

describe("useQueue", () => {
  beforeEach(() => {
    vi.mocked(api.queueSnapshot).mockResolvedValue(snapshot);
    vi.mocked(api.queuePause).mockResolvedValue(undefined);
    vi.mocked(api.queueResume).mockResolvedValue(undefined);
    vi.mocked(api.queueCancel).mockResolvedValue(undefined);
    vi.mocked(api.queuePauseAll).mockResolvedValue(undefined);
    vi.mocked(api.queueResumeAll).mockResolvedValue(undefined);
    vi.mocked(api.queueRetry).mockResolvedValue(undefined);
    vi.mocked(api.queueClearCompleted).mockResolvedValue(undefined);
    vi.mocked(api.openDownloadPath).mockResolvedValue(undefined);
  });

  it("loads the snapshot and dispatches pause", async () => {
    const { result } = renderHook(() => useQueue());
    await waitFor(() => expect(result.current.snapshot).toEqual(snapshot));

    await act(async () => {
      await result.current.pause("g1");
    });
    expect(api.queuePause).toHaveBeenCalledWith("g1");
  });

  it("dispatches bulk and completed actions", async () => {
    const { result } = renderHook(() => useQueue());
    await waitFor(() => expect(api.queueSnapshot).toHaveBeenCalled());

    await act(async () => {
      await result.current.pauseAll();
      await result.current.resumeAll();
      await result.current.clearCompleted();
      await result.current.retry("g1");
    });

    expect(api.queuePauseAll).toHaveBeenCalled();
    expect(api.queueResumeAll).toHaveBeenCalled();
    expect(api.queueClearCompleted).toHaveBeenCalled();
    expect(api.queueRetry).toHaveBeenCalledWith("g1");
  });
});
