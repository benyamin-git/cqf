import { act, renderHook, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { CaptureState } from "../../lib/types";
import { api } from "../../lib/api";
import { useCapture } from "./useCapture";

vi.mock("../../lib/api", () => ({
  api: {
    captureState: vi.fn(),
    captureArm: vi.fn(),
    captureDisarm: vi.fn(),
    captureAddText: vi.fn(),
    captureUpdateUrl: vi.fn(),
    captureRemove: vi.fn(),
    captureClear: vi.fn(),
    openExternalUrl: vi.fn(),
  },
}));

vi.mock("@tauri-apps/api/event", () => ({
  listen: vi.fn(async () => () => undefined),
}));

const idle: CaptureState = { armed: false, items: [], invalidIds: [] };
const item = {
  id: "one",
  url: "https://example.com/a",
  source: "manual" as const,
  addedAt: 1,
};

describe("useCapture", () => {
  beforeEach(() => {
    vi.mocked(api.captureState).mockResolvedValue(idle);
    vi.mocked(api.captureArm).mockResolvedValue({ ...idle, armed: true });
    vi.mocked(api.captureDisarm).mockResolvedValue(idle);
    vi.mocked(api.captureAddText).mockResolvedValue({
      armed: false,
      items: [item],
      invalidIds: [],
    });
    vi.mocked(api.captureUpdateUrl).mockResolvedValue({
      armed: false,
      items: [item],
      invalidIds: [],
    });
    vi.mocked(api.captureRemove).mockResolvedValue(idle);
    vi.mocked(api.captureClear).mockResolvedValue(idle);
    vi.mocked(api.openExternalUrl).mockResolvedValue(undefined);
  });

  it("loads the current capture state on mount", async () => {
    const { result } = renderHook(() => useCapture());

    await waitFor(() => expect(api.captureState).toHaveBeenCalled());
    expect(result.current.state).toEqual(idle);
  });

  it("arms and disarms", async () => {
    const { result } = renderHook(() => useCapture());
    await waitFor(() => expect(api.captureState).toHaveBeenCalled());

    await act(async () => {
      await result.current.arm();
    });
    expect(result.current.state.armed).toBe(true);

    await act(async () => {
      await result.current.disarm();
    });
    expect(result.current.state.armed).toBe(false);
  });

  it("adds pasted text and refreshes the list", async () => {
    const { result } = renderHook(() => useCapture());
    await waitFor(() => expect(api.captureState).toHaveBeenCalled());

    await act(async () => {
      await result.current.addText("https://example.com/a");
    });

    expect(api.captureAddText).toHaveBeenCalledWith("https://example.com/a");
    expect(result.current.state.items).toHaveLength(1);
  });

  it("surfaces and rethrows update failures", async () => {
    vi.mocked(api.captureUpdateUrl).mockRejectedValue("Only http and https links are supported.");
    const { result } = renderHook(() => useCapture());
    await waitFor(() => expect(api.captureState).toHaveBeenCalled());

    await act(async () => {
      await expect(result.current.updateUrl("one", "ftp://example.com")).rejects.toBe(
        "Only http and https links are supported.",
      );
    });
    expect(result.current.error).toBe("Only http and https links are supported.");
  });

  it("removes and clears", async () => {
    const { result } = renderHook(() => useCapture());
    await waitFor(() => expect(api.captureState).toHaveBeenCalled());

    await act(async () => {
      await result.current.remove("one");
    });
    expect(api.captureRemove).toHaveBeenCalledWith("one");

    await act(async () => {
      await result.current.clear();
    });
    expect(api.captureClear).toHaveBeenCalled();
  });
});
