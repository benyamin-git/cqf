import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import type { HistoryItem } from "../../lib/types";
import { CompletedList } from "./CompletedList";

const complete: HistoryItem = {
  id: "g1",
  url: "https://example.com/file.bin",
  filename: "file.bin",
  dir: "/tmp",
  totalBytes: 10,
  finishedAt: 1,
  status: "complete",
  error: null,
};

const failed: HistoryItem = {
  ...complete,
  id: "g2",
  filename: "failed.bin",
  status: "error",
  error: "404",
};

describe("CompletedList", () => {
  it("clears completed history", async () => {
    const user = userEvent.setup();
    const onClear = vi.fn();
    render(
      <CompletedList
        items={[complete]}
        pending={new Set()}
        onClear={onClear}
        onRetry={vi.fn()}
        onOpenFile={vi.fn()}
        onOpenFolder={vi.fn()}
      />,
    );

    await user.click(screen.getByRole("button", { name: "Clear completed" }));
    expect(onClear).toHaveBeenCalled();
  });

  it("opens completed files and retries failed items", async () => {
    const user = userEvent.setup();
    const onOpenFile = vi.fn();
    const onRetry = vi.fn();
    render(
      <CompletedList
        items={[complete, failed]}
        pending={new Set()}
        onClear={vi.fn()}
        onRetry={onRetry}
        onOpenFile={onOpenFile}
        onOpenFolder={vi.fn()}
      />,
    );

    await user.click(screen.getByRole("button", { name: "Open file.bin" }));
    expect(onOpenFile).toHaveBeenCalledWith("/tmp/file.bin");

    await user.click(screen.getByRole("button", { name: "Retry failed.bin" }));
    expect(onRetry).toHaveBeenCalledWith("g2");
  });
});
