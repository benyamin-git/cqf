import { useEffect, useState } from "react";
import { Button } from "../../components/Button";
import { Dialog } from "../../components/Dialog";
import { TextField } from "../../components/TextField";
import { api } from "../../lib/api";
import { bytesToMib, mibToBytes, validateBatch } from "./batch";

interface BatchSheetProps {
  open: boolean;
  itemCount: number;
  onClose: () => void;
  onDone: () => void;
}

export function BatchSheet({
  open,
  itemCount,
  onClose,
  onDone,
}: BatchSheetProps) {
  const [folder, setFolder] = useState("");
  const [connections, setConnections] = useState("4");
  const [concurrent, setConcurrent] = useState("3");
  const [speed, setSpeed] = useState("0");
  const [saveAsDefaults, setSaveAsDefaults] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    if (!open) return;
    let active = true;
    void api
      .settingsGet()
      .then((settings) => {
        if (!active) return;
        setFolder(settings.downloadDir);
        setConnections(String(settings.defaults.connectionsPerDownload));
        setConcurrent(String(settings.defaults.concurrentDownloads));
        setSpeed(String(bytesToMib(settings.defaults.speedLimitBytesPerSec)));
        setSaveAsDefaults(false);
        setError(null);
      })
      .catch((reason) => {
        if (active) {
          setError(
            typeof reason === "string" ? reason : "Could not load saved defaults.",
          );
        }
      });
    return () => {
      active = false;
    };
  }, [open]);

  const start = async () => {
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

    setBusy(true);
    setError(null);
    try {
      await api.captureAccept({
        downloadDir: form.downloadDir.trim(),
        connectionsPerDownload: form.connectionsPerDownload,
        concurrentDownloads: form.concurrentDownloads,
        speedLimitBytesPerSec: mibToBytes(form.speedMiB),
        saveAsDefaults,
      });
      onDone();
    } catch (reason) {
      setError(
        typeof reason === "string" ? reason : "Could not start the batch.",
      );
    } finally {
      setBusy(false);
    }
  };

  return (
    <Dialog
      open={open}
      onClose={busy ? () => undefined : onClose}
      title="Start batch"
      actions={
        <>
          <Button variant="text" onClick={onClose} disabled={busy}>
            Cancel
          </Button>
          <Button onClick={() => void start()} disabled={busy}>
            Start batch
          </Button>
        </>
      }
    >
      <p className="dialog__hint">
        {itemCount} {itemCount === 1 ? "link" : "links"} will be added to the
        queue.
      </p>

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
            void api.pickDownloadFolder().then((path) => {
              if (path) setFolder(path);
            });
          }}
          disabled={busy}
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
          disabled={busy}
        />
        <TextField
          label="Concurrent downloads"
          type="number"
          min={1}
          max={10}
          value={concurrent}
          onChange={(event) => setConcurrent(event.target.value)}
          disabled={busy}
        />
        <TextField
          label="Speed limit (MiB/s, 0 = unlimited)"
          type="number"
          min={0}
          max={1024}
          step="0.5"
          value={speed}
          onChange={(event) => setSpeed(event.target.value)}
          disabled={busy}
        />
      </div>

      <label className="checkbox-row">
        <input
          type="checkbox"
          checked={saveAsDefaults}
          onChange={(event) => setSaveAsDefaults(event.target.checked)}
          disabled={busy}
        />
        Save as defaults
      </label>

      {error ? (
        <p className="form-error" role="alert">
          {error}
        </p>
      ) : null}
    </Dialog>
  );
}
