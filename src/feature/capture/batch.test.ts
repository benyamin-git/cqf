import { describe, expect, it } from "vitest";
import { bytesToMib, mibToBytes, validateBatch } from "./batch";

const base = {
  downloadDir: "/tmp",
  connectionsPerDownload: 4,
  concurrentDownloads: 3,
  speedMiB: 0,
};

describe("batch validation", () => {
  it("rejects out-of-range connections and concurrency", () => {
    expect(validateBatch({ ...base, connectionsPerDownload: 0 })).toBeTruthy();
    expect(validateBatch({ ...base, connectionsPerDownload: 17 })).toBeTruthy();
    expect(validateBatch({ ...base, concurrentDownloads: 0 })).toBeTruthy();
    expect(validateBatch({ ...base, concurrentDownloads: 11 })).toBeTruthy();
  });

  it("accepts unlimited and in-range speed limits", () => {
    expect(validateBatch(base)).toBeNull();
    expect(validateBatch({ ...base, speedMiB: 5 })).toBeNull();
    expect(validateBatch({ ...base, speedMiB: 16 / 1024 })).toBeNull();
  });

  it("rejects tiny and huge speed limits", () => {
    expect(validateBatch({ ...base, speedMiB: 1 / 1024 })).toBeTruthy();
    expect(validateBatch({ ...base, speedMiB: 1025 })).toBeTruthy();
  });

  it("converts MiB and bytes at the boundary", () => {
    expect(mibToBytes(5)).toBe(5 * 1024 * 1024);
    expect(bytesToMib(5 * 1024 * 1024)).toBe(5);
  });
});
