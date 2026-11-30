import type { DownloadView } from "../../lib/types";
import { DownloadRow } from "./DownloadRow";

interface QueueTableProps {
  active: DownloadView[];
  waiting: DownloadView[];
  pending: Set<string>;
  onPause: (gid: string) => void;
  onResume: (gid: string) => void;
  onCancel: (gid: string) => void;
}

export function QueueTable({
  active,
  waiting,
  pending,
  onPause,
  onResume,
  onCancel,
}: QueueTableProps) {
  const rows = [...active, ...waiting];

  return (
    <div className="queue-table-wrap">
      <table className="queue-table">
        <thead>
          <tr>
            <th scope="col">Name</th>
            <th scope="col" className="queue-table__number">
              Size
            </th>
            <th scope="col">Progress</th>
            <th scope="col" className="queue-table__number">
              Speed
            </th>
            <th scope="col" className="queue-table__number">
              ETA
            </th>
            <th scope="col">Status</th>
            <th scope="col">
              <span className="sr-only">Actions</span>
            </th>
          </tr>
        </thead>
        <tbody>
          {rows.map((view) => (
            <DownloadRow
              key={view.gid}
              view={view}
              pending={pending.has(view.gid) || pending.has("all")}
              onPause={onPause}
              onResume={onResume}
              onCancel={onCancel}
            />
          ))}
        </tbody>
      </table>
    </div>
  );
}
