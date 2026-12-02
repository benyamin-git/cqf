import { useEffect, useState } from "react";
import { Button } from "../../components/Button";
import { TextField } from "../../components/TextField";
import { bytesToMib, mibToBytes, validateBatch } from "../capture/batch";
import type { Settings } from "../../lib/types";

interface DownloadsSectionProps {
  settings: Settings;
  onSave: (settings: Settings) => Promise<void>;
  onPickFolder: () => Promise<string | null>;
}

export function DownloadsSection({
  settings,
  onSave,
  onPickFolder,
}: DownloadsSectionProps) {
  const [folder, setFolder] = useState(settings.downloadDir);
  const [connections, setConnections] = useState(
    String(settings.defaults.connectionsPerDownload),
  );
  const [concurrent, setConcurrent] = useState(
    String(settings.defaults.concurrentDownloads),
  );
  const [speed, setSpeed] = useState(
    String(bytesToMib(settings.defaults.speedLimitBytesPerSec)),
  );
  const [deletePartial, setDeletePartial] = useState(
    settings.deletePartialOnCancel,
  );
  const [error, setError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    setFolder(settings.downloadDir);
    setConnections(String(settings.defaults.connectionsPerDownload));
    setConcurrent(String(settings.defaults.concurrentDownloads));
    setSpeed(String(bytesToMib(settings.defaults.speedLimitBytesPerSec)));
    setDeletePartial(settings.deletePartialOnCancel);
  }, [settings]);

  const save = async () => {
    const form = {
      downloadDir: folder,
      connectionsPerDownload: Number(connections),
      concurrentDownloads: Number(concurrent),
      speedMiB: Number(speed),
    };
    const problem = validateBatch(form);
    if (problem) {
      setError(problem);
      return;
    }

    setSaving(true);
    setError(null);
    try {
      await onSave({
        ...settings,
        downloadDir: folder.trim(),
        defaults: {
          connectionsPerDownload: form.connectionsPerDownload,
          concurrentDownloads: form.concurrentDownloads,
          speedLimitBytesPerSec: mibToBytes(form.speedMiB),
        },
        deletePartialOnCancel: deletePartial,
      });
    } catch (reason) {
      setError(
        typeof reason === "string" ? reason : "Could not save download settings.",
      );
    } finally {
      setSaving(false);
    }
  };

  return (
    <article className="card settings-section" aria-labelledby="downloads-heading">
      <h2 id="downloads-heading">Downloads</h2>
      <div className="settings-section__body">
        <div className="settings-folder">
          <TextField
            label="Download folder"
            value={folder}
            onChange={(event) => setFolder(event.target.value)}
            spellCheck={false}
          />
          <Button
            variant="tonal"
            onClick={() => {
              void onPickFolder().then((path) => {
                if (path) setFolder(path);
              });
            }}
          >
            Browse
          </Button>
        </div>

        <div className="settings-number-grid">
          <TextField
            label="Connections per download"
            type="number"
            min={1}
            max={16}
            value={connections}
            onChange={(event) => setConnections(event.target.value)}
          />
          <TextField
            label="Concurrent downloads"
            type="number"
            min={1}
            max={10}
            value={concurrent}
            onChange={(event) => setConcurrent(event.target.value)}
          />
          <TextField
            label="Speed limit (MiB/s, 0 = unlimited)"
            type="number"
            min={0}
            max={1024}
            step="0.5"
            value={speed}
            onChange={(event) => setSpeed(event.target.value)}
          />
        </div>

        <label className="checkbox-row">
          <input
            type="checkbox"
            checked={deletePartial}
            onChange={(event) => setDeletePartial(event.target.checked)}
          />
          Delete partial files when cancelling
        </label>

        {error ? (
          <p className="field__error" role="alert">
            {error}
          </p>
        ) : null}

        <div className="settings-section__actions">
          <Button onClick={() => void save()} disabled={saving}>
            Save changes
          </Button>
        </div>
      </div>
    </article>
  );
}
