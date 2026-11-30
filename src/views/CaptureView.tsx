import { EmptyState } from "../components/EmptyState";

export function CaptureView() {
  return (
    <section className="view" aria-labelledby="capture-heading">
      <header className="view__header">
        <h1 id="capture-heading">Capture</h1>
      </header>
      <EmptyState
        title="Capture is off"
        description="Use the Capture control in the top bar to start collecting links."
      />
    </section>
  );
}
