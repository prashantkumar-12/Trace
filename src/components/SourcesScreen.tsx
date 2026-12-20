import { useEffect, useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { api } from "../lib/api";
import type { SourceInfo } from "../types";

export function SourcesScreen() {
  const [sources, setSources] = useState<SourceInfo[]>([]);
  const [message, setMessage] = useState("");

  const refresh = () => {
    api.listSources().then(setSources).catch(() => {});
  };
  useEffect(refresh, []);

  const pickFile = async () => {
    const path = await open({
      multiple: false,
      filters: [{ name: "Ticket export", extensions: ["json", "csv"] }],
    });
    if (typeof path !== "string") return;
    try {
      const res = await api.importFile(path);
      setMessage(`Imported ${res.imported} tickets from ${res.kind.toUpperCase()} export`);
      refresh();
    } catch (e) {
      setMessage(String(e));
    }
  };

  const pickRepo = async () => {
    const path = await open({ directory: true, multiple: false });
    if (typeof path !== "string") return;
    setMessage("Scanning repository…");
    try {
      const res = await api.scanRepo(path);
      setMessage(`Indexed ${res.imported} commits from local repository`);
      refresh();
    } catch (e) {
      setMessage(String(e));
    }
  };

  return (
    <div className="screen">
      <h1 className="page-title">Sources</h1>
      <p className="muted">
        Import engineering history into the local knowledge base. Everything is
        processed on this machine; nothing is uploaded anywhere.
      </p>

      <div className="source-actions">
        <button className="action-btn big" onClick={pickFile}>
          Import ticket export (JSON / CSV)
        </button>
        <button className="action-btn big" onClick={pickRepo}>
          Scan local git repository
        </button>
      </div>
      {message && <p className="import-msg">{message}</p>}

      <section className="panel">
        <div className="panel-head"><h3>Imported sources</h3></div>
        {sources.length === 0 ? (
          <p className="muted pad">No sources imported yet.</p>
        ) : (
          <table className="src-table">
            <thead>
              <tr><th>Type</th><th>Location</th><th>Items</th><th>Imported</th></tr>
            </thead>
            <tbody>
              {sources.map((s, i) => (
                <tr key={i}>
                  <td>{s.kind}</td>
                  <td className="mono">{s.path}</td>
                  <td>{s.items}</td>
                  <td>{s.imported_at}</td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </section>

      <section className="panel">
        <div className="panel-head"><h3>Expected formats</h3></div>
        <div className="pad">
          <p className="muted">CSV columns: <code>id,title,summary,status,reporter,component,created</code></p>
          <p className="muted">JSON: array of objects with the same fields, plus optional <code>signals</code> array for priority evidence.</p>
        </div>
      </section>
    </div>
  );
}
