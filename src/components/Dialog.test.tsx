import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useState } from "react";
import { describe, expect, it, vi } from "vitest";
import { Button } from "./Button";
import { Dialog } from "./Dialog";

function Harness() {
  const [open, setOpen] = useState(false);
  return (
    <>
      <Button onClick={() => setOpen(true)}>Open</Button>
      <Dialog
        open={open}
        onClose={() => setOpen(false)}
        title="Batch settings"
        actions={<Button onClick={() => setOpen(false)}>Done</Button>}
      >
        <input aria-label="Folder" />
      </Dialog>
    </>
  );
}

describe("Dialog", () => {
  it("moves focus inside, closes on Escape, and restores focus", async () => {
    const user = userEvent.setup();
    render(<Harness />);
    const trigger = screen.getByRole("button", { name: "Open" });

    await user.click(trigger);
    expect(screen.getByLabelText("Folder")).toHaveFocus();

    await user.keyboard("{Escape}");
    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
    expect(trigger).toHaveFocus();
  });

  it("keeps Tab focus inside the dialog", async () => {
    const user = userEvent.setup();
    render(
      <Dialog
        open
        onClose={vi.fn()}
        title="Confirm"
        actions={<Button>Last</Button>}
      >
        <Button>First</Button>
      </Dialog>,
    );

    expect(screen.getByRole("button", { name: "First" })).toHaveFocus();
    await user.tab();
    await user.tab();
    expect(screen.getByRole("button", { name: "First" })).toHaveFocus();
  });
});
