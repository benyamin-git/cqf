import { Ban, Pause, Play } from "lucide-react";
import { IconButton } from "../../components/IconButton";
import { ProgressBar } from "../../components/ProgressBar";
import { StatusChip } from "../../components/StatusChip";
import type { StatusTone } from "../../components/StatusChip";
import { formatBytes, formatEta, formatPercent, formatSpeed } from "../../lib/format";
import type { DownloadView } from "../../lib/types";

const statusLabels: Record<DownloadView["status"], string> = {
  active: "Active",
  waiting: "Waiting",
  paused: "Paused",
  complete: "Complete",
  error: "Failed",
  removed: "Removed",
};

const statusTones: Record<DownloadView["status"], StatusTone> = {
  active: "progress",
  waiting: "neutral",
  paused: "neutral",
  complete: "success",
  error: "error",
  removed: "neutral",
};

function displayName(view: DownloadView): string {
  if (view.filename) return view.filename;
  try {
    const url = new URL(view.url);
    const tail = url.pathname.split("/").filter(Boolean).pop();
    return tail ? `${url.host}/${tail}` : url.host;
  } catch {
    return view.url || "download";
  }
}

interface DownloadRowProps {
  view: DownloadView;
  pending: boolean;
  onPause: (gid: string) => void;
  onResume: (gid: string) => void;
  onCancel: (gid: string) => void;
}

export function DownloadRow({
  view,
  pending,
  onPause,
  onResume,
  onCancel,
}: DownloadRowProps) {
  const name = displayName(view);
  const percent = formatPercent(view.completedBytes, view.totalBytes);

  return (
    <tr className="queue-row">
      <td className="queue-row__name" title={view.url}>
        {name}
      </td>
      <td className="queue-row__number">{formatBytes(view.totalBytes)}</td>
      <td>
        <div className="queue-progress">
          <ProgressBar
            value={
              view.totalBytes > 0
                ? (view.completedBytes / view.totalBytes) * 100
                : 0
            }
            label={`${name} progress`}
          />
          <span className="queue-progress__text">{percent}</span>
        </div>
      </td>
      <td className="queue-row__number">{formatSpeed(view.speedBps)}</td>
      <td className="queue-row__number">{formatEta(view.etaSecs)}</td>
      <td>
        <StatusChip tone={statusTones[view.status]}>
          {statusLabels[view.status]}
        </StatusChip>
      </td>
      <td>
        <div className="queue-row__actions">
          {view.status === "active" || view.status === "waiting" ? (
            <IconButton
              label={`Pause ${name}`}
              onClick={() => onPause(view.gid)}
              disabled={pending}
            >
              <Pause size={16} />
            </IconButton>
          ) : null}
          {view.status === "paused" ? (
            <IconButton
              label={`Resume ${name}`}
              onClick={() => onResume(view.gid)}
              disabled={pending}
            >
              <Play size={16} />
            </IconButton>
          ) : null}
          <IconButton
            label={`Cancel ${name}`}
            onClick={() => onCancel(view.gid)}
            disabled={pending}
          >
            <Ban size={16} />
          </IconButton>
        </div>
      </td>
    </tr>
  );
}

export { displayName, statusLabels, statusTones };
