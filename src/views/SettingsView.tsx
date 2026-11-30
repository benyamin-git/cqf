export function SettingsView() {
  return (
    <section className="view" aria-labelledby="settings-heading">
      <header className="view__header">
        <h1 id="settings-heading">Settings</h1>
      </header>
      <div className="settings-grid">
        <article className="card">
          <h2>Appearance</h2>
          <p>Switch theme and accent from the top bar.</p>
        </article>
        <article className="card">
          <h2>Downloads</h2>
          <p>Folder, connections, concurrency, and speed defaults.</p>
        </article>
        <article className="card">
          <h2>Engine</h2>
          <p>aria2 status and path.</p>
        </article>
      </div>
    </section>
  );
}
