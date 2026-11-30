import { render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import type { CaptureController } from "../feature/capture/useCapture";
import type { CaptureState } from "../lib/types";
import { CaptureView } from "./CaptureView";

const item = {
  id: "one",
  url: "https://example.com/a",
  source: "manual" as const,
  addedAt: 1,
};

function controller(state: CaptureState): CaptureController {
  return {
    state,
    error: null,
    refresh: vi.fn(),
    arm: vi.fn(),
    disarm: vi.fn(),
    addText: vi.fn(),
    updateUrl: vi.fn(),
    remove: vi.fn(),
    clear: vi.fn(),
    openUrl: vi.fn(),
  };
}

describe("CaptureView", () => {
  it("disables Accept when a row is invalid", () => {
    render(
      <CaptureView
        capture={controller({
          armed: false,
          items: [item],
          invalidIds: ["one"],
        })}
        onAccept={vi.fn()}
      />,
    );

    expect(screen.getByRole("button", { name: "Accept" })).toBeDisabled();
  });

  it("enables Accept for a valid non-empty list", () => {
    render(
      <CaptureView
        capture={controller({ armed: false, items: [item], invalidIds: [] })}
        onAccept={vi.fn()}
      />,
    );

    expect(screen.getByRole("button", { name: "Accept" })).toBeEnabled();
  });
});
