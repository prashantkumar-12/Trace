import { useEffect, useState } from "react";
import { api } from "../lib/api";
import type { PipelineRow, Screen } from "../types";
import { StatusPill } from "./StatusPill";

export function PipelinesScreen({
  navigate,
  filter,
}: {
  navigate: (s: Screen) => void;
  filter: "all" | "failed";
}) {
  const [rows, setRows] = useState<PipelineRow[]>([]);

  useEffect(() => {
    api.listPipelines().then(setRows).catch(() => {});
  }, []);

  const shown = filter === "failed" ? rows.filter((r) => r.status === "Failed") : rows;

  return (
    <div className="screen">
      <h1 className="page-title">{filter === "failed" ? "Alerts" : "Pipelines"}</h1>
      <p className="muted">
        {filter === "failed"
          ? `${shown.length} pipeline${shown.length === 1 ? "" : "s"} in failed state across recorded tickets`
          : `${shown.length} pipeline runs recorded across tickets`}
      </p>
      <section className="panel" style={{ marginTop: 16 }}>
        {shown.length === 0 ? (
          <p className="muted pad">Nothing here.</p>
        ) : (
          <table className="src-table">
            <thead>
              <tr><th>Pipeline</th><th>Status</th><th>Last run</th><th>Ticket</th></tr>
            </thead>
            <tbody>
              {shown.map((r, i) => (
                <tr key={i}>
                  <td className="mono">{r.name}</td>
                  <td><StatusPill status={r.status} /></td>
                  <td>{r.last_run}</td>
                  <td>
                    <button className="link-btn" onClick={() => navigate({ name: "ticket", id: r.ticket_id })}>
                      {r.ticket_id}
                    </button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </section>
    </div>
  );
}
