import { useEffect, useState } from "react";
import { Button } from "../../components/Button";
import { api } from "../../lib/api";
import type { EngineStatus } from "../../lib/types";

const stateLabels: Record<EngineStatus["state"], string> = {
  starting: "Starting",
  ready: "Ready",
  missing: "Not found",
  error: "Error",
};

export function EngineSection() {
  const [status, setStatus] = useState<EngineStatus | null>(null);
  const [busy, setBusy] = useState(false);

  const refresh = () => {
    void api
      .engineStatus()
      .then(setStatus)
      .catch(() =>
        setStatus({
          state: "error",
          version: null,
          path: null,
          error: "Could not read the engine status.",
        }),
      );
  };

  useEffect(() => {
    refresh();
  }, []);

  const changePath = async () => {
    const path = await api.enginePickPath();
    if (!path) return;
    setBusy(true);
    try {
      const next = await api.engineSetPath(path);
      setStatus(next);
    } catch (reason) {
      setStatus({
        state: "error",
        version: null,
        path,
        error: typeof reason === "string" ? reason : "Could not use that aria2c.",
      });
    } finally {
      setBusy(false);
    }
  };

  const restart = async () => {
    setBusy(true);
    try {
      setStatus(await api.engineRestart());
    } catch (reason) {
      setStatus({
        state: "error",
        version: null,
        path: null,
        error: typeof reason === "string" ? reason : "Could not restart aria2.",
      });
    } finally {
      setBusy(false);
    }
  };

  return (
    <article className="card settings-section" aria-labelledby="engine-heading">
      <h2 id="engine-heading">Engine</h2>
      <div className="settings-section__body">
        <dl className="settings-facts">
          <div>
            <dt>Status</dt>
            <dd>{status ? stateLabels[status.state] : "Checking..."}</dd>
          </div>
          <div>
            <dt>Version</dt>
            <dd>{status?.version ?? "Unknown"}</dd>
          </div>
          <div>
            <dt>Path</dt>
            <dd className="settings-path">{status?.path ?? "Not configured"}</dd>
          </div>
        </dl>
        {status?.error ? (
          <p className="field__error" role="alert">
            {status.error}
          </p>
        ) : null}
        <div className="settings-section__actions">
          <Button variant="text" onClick={() => void changePath()} disabled={busy}>
            Change path
          </Button>
          <Button variant="tonal" onClick={() => void restart()} disabled={busy}>
            Restart engine
          </Button>
        </div>
      </div>
    </article>
  );
}
