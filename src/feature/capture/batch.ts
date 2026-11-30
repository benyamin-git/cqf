export function mibToBytes(value: number): number {
  return Math.round(value * 1024 * 1024);
}

export function bytesToMib(bytes: number): number {
  return bytes / (1024 * 1024);
}

export interface BatchForm {
  downloadDir: string;
  connectionsPerDownload: number;
  concurrentDownloads: number;
  speedMiB: number;
}

export function validateBatch(form: BatchForm): string | null {
  if (!form.downloadDir.trim()) return "Choose a download folder.";
  if (!Number.isInteger(form.connectionsPerDownload) || form.connectionsPerDownload < 1 || form.connectionsPerDownload > 16) {
    return "Connections must be between 1 and 16.";
  }
  if (!Number.isInteger(form.concurrentDownloads) || form.concurrentDownloads < 1 || form.concurrentDownloads > 10) {
    return "Concurrent downloads must be between 1 and 10.";
  }
  if (
    !Number.isFinite(form.speedMiB) ||
    form.speedMiB < 0 ||
    (form.speedMiB > 0 && form.speedMiB < 16 / 1024) ||
    form.speedMiB > 1024
  ) {
    return "Speed must be 0 (unlimited) or between 16 KiB/s and 1 GiB/s.";
  }
  return null;
}
