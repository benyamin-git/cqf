import { describe, expect, it } from "vitest";
import { formatBytes, formatEta, formatPercent, formatSpeed } from "./format";

describe("formatBytes", () => {
  it("formats zero and bytes below a kibibyte", () => {
    expect(formatBytes(0)).toBe("0 B");
    expect(formatBytes(512)).toBe("512 B");
  });

  it("formats MiB and GiB", () => {
    expect(formatBytes(5 * 1024 * 1024)).toBe("5.0 MiB");
    expect(formatBytes(20 * 1024 * 1024)).toBe("20 MiB");
    expect(formatBytes(2 * 1024 * 1024 * 1024)).toBe("2.0 GiB");
  });
});

describe("formatSpeed", () => {
  it("shows a dash for zero and a per-second suffix", () => {
    expect(formatSpeed(0)).toBe("—");
    expect(formatSpeed(1024)).toBe("1.0 KiB/s");
  });
});

describe("formatEta", () => {
  it("handles null, seconds, minutes, and hours", () => {
    expect(formatEta(null)).toBe("—");
    expect(formatEta(0)).toBe("0s");
    expect(formatEta(45)).toBe("45s");
    expect(formatEta(90)).toBe("1m 30s");
    expect(formatEta(3660)).toBe("1h 1m");
  });
});

describe("formatPercent", () => {
  it("handles unknown totals and clamps", () => {
    expect(formatPercent(1, 0)).toBe("—");
    expect(formatPercent(1, 4)).toBe("25%");
    expect(formatPercent(5, 4)).toBe("100%");
  });
});
