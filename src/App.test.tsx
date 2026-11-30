import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
import App from "./App";

describe("App shell", () => {
  it("starts on Queue and switches to Capture from the nav", async () => {
    const user = userEvent.setup();
    render(<App />);

    expect(screen.getByRole("heading", { name: "Queue" })).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Capture" }));
    expect(screen.getByRole("heading", { name: "Capture" })).toBeInTheDocument();
  });

  it("marks the current destination", () => {
    render(<App />);
    expect(screen.getByRole("button", { name: "Queue" })).toHaveAttribute(
      "aria-current",
      "page",
    );
  });
});
