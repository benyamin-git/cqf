import { Link2, Plus, Trash2 } from "lucide-react";
import { useCallback, useEffect, useState } from "react";
import { Button } from "../components/Button";
import { EmptyState } from "../components/EmptyState";
import { CaptureList } from "../feature/capture/CaptureList";
import type { CaptureController } from "../feature/capture/useCapture";

interface CaptureViewProps {
  capture: CaptureController;
  onAccept?: () => void;
}

export function CaptureView({ capture, onAccept }: CaptureViewProps) {
  const [manualText, setManualText] = useState("");
  const [draftInvalid, setDraftInvalid] = useState<Set<string>>(new Set());
  const [adding, setAdding] = useState(false);

  const reportDraftValidity = useCallback((id: string, invalid: boolean) => {
    setDraftInvalid((current) => {
      const has = current.has(id);
      if (invalid === has) return current;
      const next = new Set(current);
      if (invalid) next.add(id);
      else next.delete(id);
      return next;
    });
  }, []);

  useEffect(() => {
    setDraftInvalid((current) => {
      if (current.size === 0) return current;
      const ids = new Set(capture.state.items.map((item) => item.id));
      const next = new Set([...current].filter((id) => ids.has(id)));
      return next.size === current.size ? current : next;
    });
  }, [capture.state.items]);

  const items = capture.state.items;
  const acceptDisabled =
    items.length === 0 ||
    capture.state.invalidIds.length > 0 ||
    draftInvalid.size > 0;

  const addManual = async () => {
    if (!manualText.trim()) return;
    setAdding(true);
    try {
      await capture.addText(manualText);
      setManualText("");
    } catch {
      // The hook exposes the error above.
    } finally {
      setAdding(false);
    }
  };

  return (
    <section className="view" aria-labelledby="capture-heading">
      <header className="view__header">
        <div>
          <h1 id="capture-heading">Capture</h1>
          <p className="view__subtle">
            {capture.state.armed
              ? "Listening to the clipboard. Copy links and they appear here."
              : "Review collected links, paste more, then start the download."}
          </p>
        </div>
        <span className={`capture-state${capture.state.armed ? " is-live" : ""}`}>
          {capture.state.armed ? "Live" : "Off"}
        </span>
      </header>

      {capture.error ? (
        <p className="form-error" role="alert">
          {capture.error}
        </p>
      ) : null}

      <form
        className="capture-add"
        onSubmit={(event) => {
          event.preventDefault();
          void addManual();
        }}
      >
        <label htmlFor="capture-add-input">Add links</label>
        <div className="capture-add__row">
          <input
            id="capture-add-input"
            className="capture-add__input"
            value={manualText}
            onChange={(event) => setManualText(event.target.value)}
            placeholder="Paste one or more links"
            spellCheck={false}
          />
          <Button type="submit" icon={<Plus size={16} />} disabled={adding}>
            Add
          </Button>
        </div>
      </form>

      {items.length === 0 ? (
        capture.state.armed ? (
          <EmptyState
            title="Listening for links"
            description="Copy an http or https link from another app and it will show up here."
          />
        ) : (
          <EmptyState
            title="Capture is off"
            description="Start capturing to collect every link you copy."
            action={
              <Button
                icon={<Link2 size={16} />}
                onClick={() => {
                  void capture.arm().catch(() => undefined);
                }}
              >
                Start capturing
              </Button>
            }
          />
        )
      ) : (
        <>
          <CaptureList
            items={items}
            invalidIds={capture.state.invalidIds}
            onUpdate={capture.updateUrl}
            onRemove={(id) => {
              void capture.remove(id).catch(() => undefined);
            }}
            onOpen={(url) => {
              void capture.openUrl(url);
            }}
            onDraftValidity={reportDraftValidity}
          />

          <footer className="capture-footer">
            <Button
              variant="text"
              className="capture-discard"
              icon={<Trash2 size={16} />}
              onClick={() => {
                void capture.clear().catch(() => undefined);
              }}
            >
              Discard all
            </Button>
            <span className="capture-count">
              {items.length} {items.length === 1 ? "link" : "links"}
            </span>
            <Button
              disabled={acceptDisabled || !onAccept}
              onClick={onAccept}
            >
              Accept
            </Button>
          </footer>
        </>
      )}
    </section>
  );
}
