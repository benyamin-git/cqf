import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import type { DownloadView } from "../../lib/types";
import { DownloadRow } from "./DownloadRow";

const view: DownloadView = {
  gid: "g1",
  url: "https://example.com/file.bin",
  filename: "file.bin",
  dir: "/tmp",
  totalBytes: 1000,
  completedBytes: 250,
  speedBps: 100,
  etaSecs: 8,
  status: "active",
  error: null,
  canOpen: false,
};

function renderRow(overrides: Partial<DownloadView> = {}) {
  const onPause = vi.fn();
  const onResume = vi.fn();
  const onCancel = vi.fn();
  render(
    <table>
      <tbody>
        <DownloadRow
          view={{ ...view, ...overrides }}
          pending={false}
          onPause={onPause}
          onResume={onResume}
          onCancel={onCancel}
        />
      </tbody>
    </table>,
  );
  return { onPause, onResume, onCancel };
}

describe("DownloadRow", () => {
  it("pauses and cancels an active download", async () => {
    const user = userEvent.setup();
    const { onPause, onCancel } = renderRow();

    await user.click(screen.getByRole("button", { name: "Pause file.bin" }));
    expect(onPause).toHaveBeenCalledWith("g1");

    await user.click(screen.getByRole("button", { name: "Cancel file.bin" }));
    expect(onCancel).toHaveBeenCalledWith("g1");
  });

  it("resumes a paused download", async () => {
    const user = userEvent.setup();
    const { onResume } = renderRow({ status: "paused" });

    await user.click(screen.getByRole("button", { name: "Resume file.bin" }));
    expect(onResume).toHaveBeenCalledWith("g1");
  });
});
