import { Check, Clipboard, Terminal } from "lucide-react";
import { useState } from "react";
import { Button } from "../components/Button";
import { api } from "../lib/api";
import type { EngineStatus } from "../lib/types";

const commands = [
  { manager: "Debian / Ubuntu", command: "sudo apt install aria2" },
  { manager: "Arch", command: "sudo pacman -S aria2" },
  { manager: "Fedora", command: "sudo dnf install aria2" },
];

interface EngineSetupProps {
  status: EngineStatus;
}

export function EngineSetup({ status }: EngineSetupProps) {
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [copied, setCopied] = useState<string | null>(null);

  const locate = async () => {
    const path = await api.enginePickPath();
    if (!path) return;
    setBusy(true);
    setError(null);
    try {
      const next = await api.engineSetPath(path);
      if (next.state !== "ready") {
        setError(next.error ?? "aria2 did not become ready.");
      }
    } catch (reason) {
      setError(typeof reason === "string" ? reason : "Could not start aria2.");
    } finally {
      setBusy(false);
    }
  };

  const retry = async () => {
    setBusy(true);
    setError(null);
    try {
      const next = await api.engineRestart();
      if (next.state !== "ready") {
        setError(next.error ?? "aria2 still could not start.");
      }
    } catch (reason) {
      setError(typeof reason === "string" ? reason : "Could not restart aria2.");
    } finally {
      setBusy(false);
    }
  };

  const copy = async (command: string) => {
    try {
      await navigator.clipboard.writeText(command);
      setCopied(command);
      window.setTimeout(() => setCopied(null), 1500);
    } catch {
      setError("Could not copy the command.");
    }
  };

  return (
    <main className="engine-setup">
      <section className="engine-setup__card" aria-labelledby="engine-setup-heading">
        <div className="engine-setup__mark" aria-hidden="true">
          <Terminal size={28} />
        </div>
        <p className="engine-setup__eyebrow">Engine required</p>
        <h1 id="engine-setup-heading">aria2 is not installed</h1>
        <p className="engine-setup__lead">
          CQF uses aria2 to download files. Install it with your package manager,
          or point CQF at an existing <code>aria2c</code> binary.
        </p>

        <ul className="engine-setup__commands">
          {commands.map((item) => (
            <li key={item.manager}>
              <span>{item.manager}</span>
              <code>{item.command}</code>
              <Button
                variant="text"
                icon={
                  copied === item.command ? (
                    <Check size={15} />
                  ) : (
                    <Clipboard size={15} />
                  )
                }
                aria-label={`Copy ${item.manager} command`}
                onClick={() => void copy(item.command)}
              >
                {copied === item.command ? "Copied" : "Copy"}
              </Button>
            </li>
          ))}
        </ul>

        {error ?? status.error ? (
          <p className="form-error" role="alert">
            {error ?? status.error}
          </p>
        ) : null}

        <div className="engine-setup__actions">
          <Button variant="tonal" onClick={() => void retry()} disabled={busy}>
            Retry detection
          </Button>
          <Button onClick={() => void locate()} disabled={busy}>
            Locate aria2c
          </Button>
        </div>
      </section>
    </main>
  );
}
