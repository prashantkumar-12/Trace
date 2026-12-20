import { useEffect, useState } from "react";
import { openUrl } from "@tauri-apps/plugin-opener";
import { api } from "../lib/api";
import type { Screen, TicketDetail } from "../types";
import { PriorityBadge } from "./PriorityBadge";
import { StatusPill } from "./StatusPill";

export function TicketView({
  id,
  navigate,
  goBack,
}: {
  id: string;
  navigate: (s: Screen) => void;
  goBack: () => void;
}) {
  const [ticket, setTicket] = useState<TicketDetail | null>(null);
  const [error, setError] = useState("");

  useEffect(() => {
    setTicket(null);
    api.getTicket(id).then(setTicket).catch((e) => setError(String(e)));
  }, [id]);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "s") {
        e.preventDefault();
        if (ticket) {
          api.toggleSaved(ticket.id).then((saved) => setTicket({ ...ticket, saved }));
        }
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [ticket]);

  if (error) return <div className="screen"><p className="muted">{error}</p></div>;
  if (!ticket) return <div className="screen"><p className="muted">Loading…</p></div>;

  const jiraBase = localStorage.getItem("jiraBase") || "";

  return (
    <div className="screen ticket-screen">
      <div className="ticket-content">
        <button className="back-link" onClick={goBack}>← Back</button>

        <div className="ticket-head">
          <div>
            <div className="ticket-head-row">
              <h1>{ticket.id}</h1>
              <StatusPill status={ticket.status} />
              <button
                className={"save-btn" + (ticket.saved ? " on" : "")}
                title="Save (⌘S)"
                onClick={() =>
                  api.toggleSaved(ticket.id).then((saved) => setTicket({ ...ticket, saved }))
                }
              >
                {ticket.saved ? "★ Saved" : "☆ Save"}
              </button>
            </div>
            <p className="ticket-h-title">{ticket.title}</p>
            <PriorityBadge result={ticket.priority} />
          </div>
        </div>

        <p className="ticket-summary">{ticket.summary}</p>

        {ticket.historical_issue && (
          <div className="hist-issue">
            <span className="hist-label">Historical issue</span>
            <p>{ticket.historical_issue}</p>
          </div>
        )}

        {ticket.repos.length > 0 && (
          <section className="panel">
            <div className="panel-head"><h3>Code &amp; files changed</h3></div>
            <div className="timeline">
              {ticket.repos.map((r, i) => (
                <div key={r.repo} className="timeline-item">
                  <div className={"timeline-dot dot-" + (i % 4)} />
                  <div className="timeline-body">
                    <div className="timeline-top">
                      <span className={"repo-tag tag-" + (i % 4)}>{r.repo}</span>
                      <span className="muted">{r.files.length} file{r.files.length === 1 ? "" : "s"} changed</span>
                    </div>
                    <ul className="file-list">
                      {r.files.map((f) => (
                        <li key={f.path}>
                          <span className="file-path">{f.path}</span>
                          <span className="diffstat">
                            <em className="add">+{f.lines_added}</em>
                            <em className="rem">-{f.lines_removed}</em>
                          </span>
                        </li>
                      ))}
                    </ul>
                  </div>
                </div>
              ))}
            </div>
          </section>
        )}

        {ticket.similar.length > 0 && (
          <section className="panel">
            <div className="panel-head"><h3>Similar work</h3></div>
            <div className="ticket-list">
              {ticket.similar.map((t) => (
                <button key={t.id} className="ticket-row" onClick={() => navigate({ name: "ticket", id: t.id })}>
                  <div className="ticket-main">
                    <span className="ticket-id">{t.id}</span>
                    <span className="ticket-title">{t.title}</span>
                  </div>
                  <div className="ticket-meta">
                    <span className="muted">{t.created}</span>
                    <StatusPill status={t.status} />
                  </div>
                </button>
              ))}
            </div>
          </section>
        )}
      </div>

      <aside className="context-rail">
        <div className="rail-card">
          <h4>Context</h4>
          <dl className="kv">
            <dt>Component</dt><dd>{ticket.component || "—"}</dd>
            <dt>Reporter</dt><dd>{ticket.reporter || "—"}</dd>
            <dt>Created</dt><dd>{ticket.created || "—"}</dd>
          </dl>
        </div>

        {ticket.notices.length > 0 && (
          <div className="rail-card">
            <h4>Worth noticing</h4>
            <ul className="notice-list">
              {ticket.notices.map((n) => (
                <li key={n}>{n}</li>
              ))}
            </ul>
          </div>
        )}

        {ticket.pipelines.length > 0 && (
          <div className="rail-card">
            <h4>Related pipelines</h4>
            <ul className="pipeline-list">
              {ticket.pipelines.map((p) => (
                <li key={p.name}>
                  <span className="pipe-name">{p.name}</span>
                  <span className="pipe-meta">
                    <StatusPill status={p.status} />
                    <span className="muted">{p.last_run}</span>
                  </span>
                </li>
              ))}
            </ul>
          </div>
        )}

        {jiraBase && (
          <div className="rail-card">
            <h4>Quick actions</h4>
            <button
              className="action-btn"
              onClick={() => openUrl(`${jiraBase.replace(/\/$/, "")}/browse/${ticket.id}`)}
            >
              Open in Jira
            </button>
          </div>
        )}
      </aside>
    </div>
  );
}
