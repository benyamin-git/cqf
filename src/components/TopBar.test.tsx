import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { TopBar } from "./TopBar";

function renderBar(updateVersion?: string, onUpdateClick?: () => void) {
  render(
    <TopBar
      view="queue"
      onViewChange={vi.fn()}
      theme="light"
      accent="blue"
      onCycleTheme={vi.fn()}
      onCycleAccent={vi.fn()}
      captureArmed={false}
      captureCount={0}
      onToggleCapture={vi.fn()}
      updateVersion={updateVersion}
      onUpdateClick={onUpdateClick}
    />,
  );
}

describe("TopBar", () => {
  it("shows the update chip only when an update is available", () => {
    renderBar();
    expect(screen.queryByRole("button", { name: /Update v/ })).toBeNull();
  });

  it("opens the update dialog from the chip", async () => {
    const user = userEvent.setup();
    const onUpdateClick = vi.fn();
    renderBar("0.2.0", onUpdateClick);

    await user.click(screen.getByRole("button", { name: "Update v0.2.0" }));
    expect(onUpdateClick).toHaveBeenCalled();
  });
});
