import { EmptyState } from "../components/EmptyState";

export function QueueView() {
  return (
    <section className="view" aria-labelledby="queue-heading">
      <header className="view__header">
        <h1 id="queue-heading">Queue</h1>
      </header>
      <EmptyState
        title="Nothing downloading"
        description="Arm Capture to collect links from the clipboard."
      />
    </section>
  );
}
