import { useEffect, useState } from "react";
import { api } from "../lib/api";
import type { ChangeRow, Screen } from "../types";

export function ChangesScreen({ navigate }: { navigate: (s: Screen) => void }) {
  const [rows, setRows] = useState<ChangeRow[]>([]);

  useEffect(() => {
    api.listChanges().then(setRows).catch(() => {});
  }, []);

  return (
    <div className="screen">
      <h1 className="page-title">Changes</h1>
      <p className="muted">{rows.length} file changes recorded across tickets</p>
      <section className="panel" style={{ marginTop: 16 }}>
        <table className="src-table">
          <thead>
            <tr><th>Repo</th><th>File</th><th>Lines</th><th>Ticket</th></tr>
          </thead>
          <tbody>
            {rows.map((r, i) => (
              <tr key={i}>
                <td><span className="repo-tag tag-0">{r.repo}</span></td>
                <td className="mono">{r.path}</td>
                <td>
                  <span className="diffstat">
                    <em className="add">+{r.lines_added}</em>
                    <em className="rem">-{r.lines_removed}</em>
                  </span>
                </td>
                <td>
                  <button className="link-btn" onClick={() => navigate({ name: "ticket", id: r.ticket_id })}>
                    {r.ticket_id}
                  </button>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </section>
    </div>
  );
}
