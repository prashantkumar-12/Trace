import { useEffect, useState } from "react";
import { openUrl } from "@tauri-apps/plugin-opener";
import { api } from "../lib/api";
import type { Screen, SearchResponse, TicketDetail } from "../types";
import { StatusPill } from "./StatusPill";
import { PriorityBadge } from "./PriorityBadge";

const EXAMPLES = ["DATA-142", "orders discount", "external schema", "product_id"];
const FILTERS = ["All", "Tickets", "Code", "Pipelines"] as const;
type Filter = (typeof FILTERS)[number];

function matchPct(score: number): number {
  if (score <= 0) return 0;
  return Math.min(97, Math.round(100 * (score / (score + 1.1))));
}

export function HomeScreen({
  query,
  navigate,
  runSearch,
}: {
  query?: string;
  navigate: (s: Screen) => void;
  runSearch: (q: string) => void;
}) {
  const [results, setResults] = useState<SearchResponse | null>(null);
  const [context, setContext] = useState<TicketDetail | null>(null);
  const [filter, setFilter] = useState<Filter>("All");
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    if (!query) {
      setResults(null);
      setContext(null);
      return;
    }
    setBusy(true);
    setFilter("All");
    api
      .search(query)
      .then(async (r) => {
        setResults(r);
        if (r.tickets[0]) setContext(await api.getTicket(r.tickets[0].id));
        else setContext(null);
      })
      .finally(() => setBusy(false));
  }, [query]);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if ((e.metaKey || e.ctrlKey) && e.key === "Enter" && results?.tickets[0]) {
        navigate({ name: "ticket", id: results.tickets[0].id });
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [results, navigate]);

  if (!query) {
    return (
      <div className="screen">
        <div className="hero">
          <h1>What are you working on?</h1>
          <p className="muted">
            Search tickets, tables, pipelines, columns or technical terms across
            your engineering history.
          </p>
          <div className="chips">
            {EXAMPLES.map((e) => (
              <button key={e} className="chip" onClick={() => runSearch(e)}>{e}</button>
            ))}
          </div>
        </div>
      </div>
    );
  }

  if (busy && !results) {
    return <div className="screen"><p className="muted">Searching…</p></div>;
  }

  if (!results) return null;

  const top = results.tickets[0];
  const lastChange = results.tickets
    .slice()
    .sort((a, b) => (a.created < b.created ? 1 : -1))[0];
  const jiraBase = localStorage.getItem("jiraBase") || "";
  const bitbucketBase = localStorage.getItem("bitbucketBase") || "";
  const airflowBase = localStorage.getItem("airflowBase") || "";

  const showTickets = filter === "All" || filter === "Tickets";
  const showCode = filter === "All" || filter === "Code";
  const showPipes = filter === "Pipelines";

  return (
    <div className="home-grid">
      <div className="home-left">
        <div className="results-head">
          <div>
            <h2>
              {results.total > 0
                ? `Found ${results.total} relevant result${results.total === 1 ? "" : "s"}`
                : "No matches in local knowledge base"}
            </h2>
            <span className="muted">Across tickets, code changes and pipelines</span>
          </div>
          <div className="filter-chips">
            {FILTERS.map((f) => (
              <button
                key={f}
                className={"filter-chip" + (filter === f ? " on" : "")}
                onClick={() => setFilter(f)}
              >
                {f}
              </button>
            ))}
          </div>
        </div>

        {results.tickets.length > 0 && (
          <div className="stat-row">
            {top && (
              <button className="stat-card" onClick={() => navigate({ name: "ticket", id: top.id })}>
                <div className="stat-ico ico-indigo">
                  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round">
                    <path d="M7 3h10a1 1 0 011 1v17l-6-3.5L6 21V4a1 1 0 011-1z" />
                  </svg>
                </div>
                <span className="stat-label c-indigo">Most similar ticket</span>
                <span className="stat-value">{top.id}</span>
                <span className="stat-sub">{top.title}</span>
                {top.score > 0 && <span className="match-pill">{matchPct(top.score)}% match</span>}
              </button>
            )}
            <div className="stat-card">
              <div className="stat-ico ico-green">
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round">
                  <path d="M8 6l-5 6 5 6M16 6l5 6-5 6" />
                </svg>
              </div>
              <span className="stat-label c-green">Repos likely involved</span>
              <span className="stat-value">{results.repo_summary.length}</span>
              <span className="stat-sub">{results.repo_summary.map((r) => r.repo).slice(0, 3).join(", ") || "—"}</span>
            </div>
            <div className="stat-card">
              <div className="stat-ico ico-amber">
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round">
                  <path d="M12 9v4m0 4h.01M10.3 3.9L1.8 18a2 2 0 001.7 3h17a2 2 0 001.7-3L13.7 3.9a2 2 0 00-3.4 0z" />
                </svg>
              </div>
              <span className="stat-label c-amber">Things to notice</span>
              <span className="stat-value">{results.notices.length}</span>
              <span className="stat-sub">{results.notices.slice(0, 2).join(" · ") || "—"}</span>
            </div>
            {lastChange && (
              <div className="stat-card">
                <div className="stat-ico ico-blue">
                  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round">
                    <path d="M12 8v4l3 2M21 12a9 9 0 11-18 0 9 9 0 0118 0z" />
                  </svg>
                </div>
                <span className="stat-label c-blue">Last similar change</span>
                <span className="stat-value">{lastChange.created}</span>
                <span className="stat-sub">{lastChange.id} · {lastChange.title}</span>
              </div>
            )}
          </div>
        )}

        {showTickets && results.tickets.length > 0 && (
          <section className="panel">
            <div className="panel-head">
              <h3>Similar tickets</h3>
              <button className="link-btn" onClick={() => navigate({ name: "tickets" })}>View all</button>
            </div>
            <div className="ticket-list">
              {results.tickets.map((t, i) => (
                <button
                  key={t.id}
                  className={"ticket-row" + (i === 0 ? " top-hit" : "")}
                  onClick={() => navigate({ name: "ticket", id: t.id })}
                >
                  <span className={"row-ico" + (i === 0 ? " star" : "")}>
                    {i === 0 ? "★" : "◷"}
                  </span>
                  <div className="ticket-main">
                    <span className="ticket-id">{t.id}</span>
                    <span className="ticket-title">{t.title}</span>
                  </div>
                  <div className="ticket-mid">
                    <span className="repos-line">
                      {t.repo_count > 0
                        ? `${t.repo_count} repo${t.repo_count === 1 ? "" : "s"} changed`
                        : "no code changes"}
                    </span>
                    {t.repos.length > 0 && <span className="muted">{t.repos.join(", ")}</span>}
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

        {showCode && context && context.repos.length > 0 && (
          <section className="panel">
            <div className="panel-head">
              <h3>Code &amp; files that were changed</h3>
              <span className="muted">{context.id}</span>
            </div>
            <div className="timeline">
              {context.repos.map((r, i) => (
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
                          <span className="file-path">
                            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.6" strokeLinecap="round" strokeLinejoin="round">
                              <path d="M13 3H6a1 1 0 00-1 1v16a1 1 0 001 1h12a1 1 0 001-1V9l-6-6zM13 3v6h6" />
                            </svg>
                            {f.path}
                          </span>
                          <span className="diffstat">
                            <em className="add">+{f.lines_added} lines</em>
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

        {showCode && results.commits.length > 0 && (
          <section className="panel">
            <div className="panel-head"><h3>Related commits</h3><span className="muted">from imported git history</span></div>
            <div className="commit-list">
              {results.commits.map((c) => (
                <div key={c.hash} className="commit-row">
                  <span className="repo-tag tag-0">{c.repo}</span>
                  <span className="commit-msg">{c.message}</span>
                  <span className="muted">{c.author} · {c.date}</span>
                </div>
              ))}
            </div>
          </section>
        )}

        {showPipes && context && context.pipelines.length > 0 && (
          <section className="panel">
            <div className="panel-head"><h3>Pipelines for {context.id}</h3></div>
            <ul className="pipeline-list pad">
              {context.pipelines.map((p) => (
                <li key={p.name}>
                  <span className="pipe-name">{p.name}</span>
                  <span className="pipe-meta">
                    <StatusPill status={p.status} />
                    <span className="muted">Last run: {p.last_run}</span>
                  </span>
                </li>
              ))}
            </ul>
          </section>
        )}
      </div>

      {context && (
        <aside className="context-rail">
          <div className="rail-card">
            <h4>Context from this ticket</h4>
            <div className="ctx-head">
              <span className="ctx-id">{context.id}</span>
              <StatusPill status={context.status} />
            </div>
            <p className="ctx-title">{context.title}</p>
            <p className="ctx-summary">{context.summary}</p>
            <dl className="kv">
              <dt>Component</dt><dd>{context.component || "—"}</dd>
              <dt>Reporter</dt><dd>{context.reporter || "—"}</dd>
              <dt>Priority</dt>
              <dd><PriorityBadge result={context.priority} compact /></dd>
            </dl>
          </div>

          {context.notices.length > 0 && (
            <div className="rail-card">
              <h4>Key insights</h4>
              <ul className="insight-list">
                {context.notices.map((n, i) => (
                  <li key={n}>
                    <span className={"insight-dot id-" + (i % 3)}>
                      {i % 3 === 0 ? "✓" : i % 3 === 1 ? "!" : "i"}
                    </span>
                    <span>{n}</span>
                  </li>
                ))}
              </ul>
            </div>
          )}

          {context.pipelines.length > 0 && (
            <div className="rail-card">
              <h4>Related pipelines</h4>
              <ul className="pipeline-list">
                {context.pipelines.map((p) => (
                  <li key={p.name}>
                    <span className="pipe-name">{p.name}</span>
                    <span className="pipe-meta">
                      <StatusPill status={p.status} />
                      <span className="muted">Last run: {p.last_run}</span>
                    </span>
                  </li>
                ))}
              </ul>
            </div>
          )}

          {(jiraBase || bitbucketBase || airflowBase) && (
            <div className="rail-card">
              <h4>Quick actions</h4>
              <div className="qa-row">
                {jiraBase && (
                  <button className="action-btn" onClick={() => openUrl(`${jiraBase.replace(/\/$/, "")}/browse/${context.id}`)}>
                    Open in Jira
                  </button>
                )}
                {bitbucketBase && (
                  <button className="action-btn" onClick={() => openUrl(bitbucketBase)}>
                    Search in Bitbucket
                  </button>
                )}
                {airflowBase && (
                  <button className="action-btn" onClick={() => openUrl(airflowBase)}>
                    Open in Airflow
                  </button>
                )}
              </div>
            </div>
          )}
        </aside>
      )}
    </div>
  );
}
