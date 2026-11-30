import { Pause, Play } from "lucide-react";
import { Button } from "../components/Button";
import { EmptyState } from "../components/EmptyState";
import { CompletedList } from "../feature/queue/CompletedList";
import { QueueTable } from "../feature/queue/QueueTable";
import { useQueue } from "../feature/queue/useQueue";
import { formatSpeed } from "../lib/format";

export function QueueView() {
  const queue = useQueue();
  const snapshot = queue.snapshot;
  const active = snapshot?.active ?? [];
  const waiting = snapshot?.waiting ?? [];
  const completed = snapshot?.completed ?? [];
  const running = active.length + waiting.length;
  const hasPaused = waiting.some((view) => view.status === "paused");

  return (
    <section className="view" aria-labelledby="queue-heading">
      <header className="view__header">
        <div>
          <h1 id="queue-heading">Queue</h1>
          <p className="view__subtle">
            {snapshot
              ? `${running} ${running === 1 ? "download" : "downloads"} · ${formatSpeed(
                  snapshot.totals.downSpeedBps,
                )}`
              : "Loading the download queue…"}
          </p>
        </div>
        <div className="queue-toolbar">
          <Button
            variant="tonal"
            icon={<Pause size={16} />}
            disabled={running === 0 || queue.pending.has("all")}
            onClick={() => void queue.pauseAll()}
          >
            Pause all
          </Button>
          <Button
            variant="tonal"
            icon={<Play size={16} />}
            disabled={!hasPaused || queue.pending.has("all")}
            onClick={() => void queue.resumeAll()}
          >
            Resume all
          </Button>
        </div>
      </header>

      {queue.error ? (
        <p className="form-error" role="alert">
          {queue.error}
        </p>
      ) : null}

      {!snapshot ? null : running === 0 && completed.length === 0 ? (
        <EmptyState
          title="Nothing downloading"
          description="Arm Capture to collect links from the clipboard."
        />
      ) : (
        <>
          {running > 0 ? (
            <QueueTable
              active={active}
              waiting={waiting}
              pending={queue.pending}
              onPause={(gid) => {
                void queue.pause(gid);
              }}
              onResume={(gid) => {
                void queue.resume(gid);
              }}
              onCancel={(gid) => {
                void queue.cancel(gid);
              }}
            />
          ) : null}
          <CompletedList
            items={completed}
            pending={queue.pending}
            onClear={() => void queue.clearCompleted()}
            onRetry={(id) => void queue.retry(id)}
            onOpenFile={(path) => void queue.openFile(path)}
            onOpenFolder={(path) => void queue.openFolder(path)}
          />
        </>
      )}
    </section>
  );
}
