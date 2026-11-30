import { FileText, FolderOpen, RotateCcw, Trash2 } from "lucide-react";
import { Button } from "../../components/Button";
import { IconButton } from "../../components/IconButton";
import { formatBytes } from "../../lib/format";
import type { HistoryItem } from "../../lib/types";

function pathFor(item: HistoryItem): string {
  const separator = item.dir.includes("\\") ? "\\" : "/";
  return `${item.dir.replace(/[\\/]$/, "")}${separator}${item.filename}`;
}

interface CompletedListProps {
  items: HistoryItem[];
  pending: Set<string>;
  onClear: () => void;
  onRetry: (id: string) => void;
  onOpenFile: (path: string) => void;
  onOpenFolder: (path: string) => void;
}

export function CompletedList({
  items,
  pending,
  onClear,
  onRetry,
  onOpenFile,
  onOpenFolder,
}: CompletedListProps) {
  if (items.length === 0) return null;

  return (
    <section className="completed" aria-labelledby="completed-heading">
      <div className="completed__header">
        <h2 id="completed-heading">Completed</h2>
        <Button
          variant="text"
          icon={<Trash2 size={16} />}
          onClick={onClear}
          disabled={pending.has("history")}
        >
          Clear completed
        </Button>
      </div>

      <ul className="completed-list">
        {items.map((item) => {
          const path = pathFor(item);
          const busy = pending.has(item.id);
          return (
            <li key={item.id} className="completed-row">
              <div className="completed-row__main">
                <span className="completed-row__name" title={item.url}>
                  {item.filename || item.url}
                </span>
                <span className="completed-row__meta">
                  {formatBytes(item.totalBytes)}
                </span>
                <span
                  className={`completed-row__status completed-row__status--${item.status}`}
                >
                  {item.status === "complete" ? "Complete" : "Failed"}
                </span>
                {item.error ? (
                  <span className="completed-row__error">{item.error}</span>
                ) : null}
              </div>
              <div className="completed-row__actions">
                {item.status === "complete" ? (
                  <>
                    <IconButton
                      label={`Open ${item.filename}`}
                      onClick={() => onOpenFile(path)}
                      disabled={busy}
                    >
                      <FileText size={16} />
                    </IconButton>
                    <IconButton
                      label={`Show ${item.filename} in folder`}
                      onClick={() => onOpenFolder(path)}
                      disabled={busy}
                    >
                      <FolderOpen size={16} />
                    </IconButton>
                  </>
                ) : (
                  <IconButton
                    label={`Retry ${item.filename}`}
                    onClick={() => onRetry(item.id)}
                    disabled={busy}
                  >
                    <RotateCcw size={16} />
                  </IconButton>
                )}
              </div>
            </li>
          );
        })}
      </ul>
    </section>
  );
}
