use rusqlite::{params, Connection, OptionalExtension, Result};

use crate::priority::{self, Rules};
use crate::types::*;

pub fn init(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS tickets (
            id TEXT PRIMARY KEY,
            title TEXT NOT NULL,
            summary TEXT NOT NULL DEFAULT '',
            status TEXT NOT NULL DEFAULT 'Open',
            reporter TEXT NOT NULL DEFAULT '',
            component TEXT NOT NULL DEFAULT '',
            created TEXT NOT NULL DEFAULT '',
            historical_issue TEXT NOT NULL DEFAULT ''
        );
        CREATE TABLE IF NOT EXISTS ticket_files (
            ticket_id TEXT NOT NULL,
            repo TEXT NOT NULL,
            path TEXT NOT NULL,
            lines_added INTEGER NOT NULL DEFAULT 0,
            lines_removed INTEGER NOT NULL DEFAULT 0
        );
        CREATE TABLE IF NOT EXISTS pipelines (
            ticket_id TEXT NOT NULL,
            name TEXT NOT NULL,
            status TEXT NOT NULL,
            last_run TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS signals (
            ticket_id TEXT NOT NULL,
            factor TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS notices (
            ticket_id TEXT NOT NULL,
            label TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS commits (
            repo TEXT NOT NULL,
            hash TEXT NOT NULL,
            message TEXT NOT NULL,
            author TEXT NOT NULL,
            date TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS recent (
            query TEXT PRIMARY KEY,
            ts INTEGER NOT NULL
        );
        CREATE TABLE IF NOT EXISTS saved (
            ticket_id TEXT PRIMARY KEY,
            ts INTEGER NOT NULL
        );
        CREATE TABLE IF NOT EXISTS sources (
            kind TEXT NOT NULL,
            path TEXT NOT NULL,
            items INTEGER NOT NULL,
            imported_at TEXT NOT NULL
        );
        ",
    )?;
    // FTS5 index; fall back silently to LIKE search when unavailable.
    let _ = conn.execute_batch(
        "
        CREATE VIRTUAL TABLE IF NOT EXISTS fts USING fts5(ticket_id UNINDEXED, body);
        CREATE VIRTUAL TABLE IF NOT EXISTS fts_commits USING fts5(repo UNINDEXED, hash UNINDEXED, author UNINDEXED, date UNINDEXED, body);
        ",
    );
    Ok(())
}

pub fn fts_available(conn: &Connection) -> bool {
    conn.prepare("SELECT count(*) FROM fts").is_ok()
}

pub fn reindex_ticket(conn: &Connection, id: &str) -> Result<()> {
    if !fts_available(conn) {
        return Ok(());
    }
    conn.execute("DELETE FROM fts WHERE ticket_id = ?1", params![id])?;
    let body: String = conn.query_row(
        "
        SELECT t.id || ' ' || t.title || ' ' || t.summary || ' ' || t.historical_issue || ' ' ||
               t.component || ' ' ||
               COALESCE((SELECT group_concat(repo || ' ' || path, ' ') FROM ticket_files WHERE ticket_id = t.id), '') || ' ' ||
               COALESCE((SELECT group_concat(name, ' ') FROM pipelines WHERE ticket_id = t.id), '') || ' ' ||
               COALESCE((SELECT group_concat(label, ' ') FROM notices WHERE ticket_id = t.id), '')
        FROM tickets t WHERE t.id = ?1
        ",
        params![id],
        |r| r.get(0),
    )?;
    conn.execute(
        "INSERT INTO fts(ticket_id, body) VALUES (?1, ?2)",
        params![id, body],
    )?;
    Ok(())
}

fn fts_query(raw: &str) -> String {
    raw.split_whitespace()
        .map(|t| format!("\"{}\"", t.replace('"', "")))
        .collect::<Vec<_>>()
        .join(" OR ")
}

fn ticket_repos(conn: &Connection, id: &str) -> Result<Vec<String>> {
    let mut stmt =
        conn.prepare("SELECT DISTINCT repo FROM ticket_files WHERE ticket_id = ?1 ORDER BY repo")?;
    let rows = stmt.query_map(params![id], |r| r.get(0))?;
    rows.collect()
}

fn summary_row(conn: &Connection, id: &str, score: f64) -> Result<Option<TicketSummary>> {
    let base = conn
        .query_row(
            "SELECT id, title, status, created FROM tickets WHERE id = ?1",
            params![id],
            |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                ))
            },
        )
        .optional()?;
    let Some((tid, title, status, created)) = base else {
        return Ok(None);
    };
    let repos = ticket_repos(conn, &tid)?;
    Ok(Some(TicketSummary {
        repo_count: repos.len() as i64,
        id: tid,
        title,
        status,
        created,
        repos,
        score,
    }))
}

pub fn search(conn: &Connection, query: &str) -> Result<SearchResponse> {
    let q = query.trim();
    let mut hits: Vec<(String, f64)> = Vec::new();

    if q.is_empty() {
        let mut stmt =
            conn.prepare("SELECT id FROM tickets ORDER BY created DESC LIMIT 20")?;
        let ids = stmt.query_map([], |r| r.get::<_, String>(0))?;
        for id in ids {
            hits.push((id?, 0.0));
        }
    } else if fts_available(conn) {
        let mut stmt = conn.prepare(
            "SELECT ticket_id, bm25(fts) FROM fts WHERE fts MATCH ?1 ORDER BY bm25(fts) LIMIT 25",
        )?;
        let rows = stmt.query_map(params![fts_query(q)], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, f64>(1)?))
        })?;
        for row in rows {
            let (id, rank) = row?;
            hits.push((id, -rank));
        }
    } else {
        let like = format!("%{}%", q);
        let mut stmt = conn.prepare(
            "SELECT id FROM tickets WHERE id LIKE ?1 OR title LIKE ?1 OR summary LIKE ?1 LIMIT 25",
        )?;
        let ids = stmt.query_map(params![like], |r| r.get::<_, String>(0))?;
        for id in ids {
            hits.push((id?, 1.0));
        }
    }

    let mut tickets = Vec::new();
    for (id, score) in &hits {
        if let Some(t) = summary_row(conn, id, *score)? {
            tickets.push(t);
        }
    }

    let ids: Vec<String> = tickets.iter().map(|t| t.id.clone()).collect();
    let (repo_summary, notices) = aggregate(conn, &ids)?;
    let commits = search_commits(conn, q)?;

    Ok(SearchResponse {
        total: tickets.len() + commits.len(),
        tickets,
        repo_summary,
        notices,
        commits,
    })
}

fn aggregate(conn: &Connection, ids: &[String]) -> Result<(Vec<RepoCount>, Vec<String>)> {
    if ids.is_empty() {
        return Ok((Vec::new(), Vec::new()));
    }
    let placeholders = ids.iter().map(|_| "?").collect::<Vec<_>>().join(",");
    let params_vec: Vec<&dyn rusqlite::types::ToSql> =
        ids.iter().map(|s| s as &dyn rusqlite::types::ToSql).collect();

    let mut repo_summary = Vec::new();
    let sql = format!(
        "SELECT repo, COUNT(DISTINCT ticket_id) c FROM ticket_files WHERE ticket_id IN ({placeholders}) GROUP BY repo ORDER BY c DESC LIMIT 6"
    );
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map(params_vec.as_slice(), |r| {
        Ok(RepoCount {
            repo: r.get(0)?,
            count: r.get(1)?,
        })
    })?;
    for r in rows {
        repo_summary.push(r?);
    }

    let mut notices = Vec::new();
    let sql = format!(
        "SELECT label, COUNT(*) c FROM notices WHERE ticket_id IN ({placeholders}) GROUP BY label ORDER BY c DESC LIMIT 5"
    );
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map(params_vec.as_slice(), |r| r.get::<_, String>(0))?;
    for r in rows {
        notices.push(r?);
    }

    Ok((repo_summary, notices))
}

fn search_commits(conn: &Connection, q: &str) -> Result<Vec<CommitHit>> {
    if q.is_empty() {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    let has_fts = conn.prepare("SELECT count(*) FROM fts_commits").is_ok();
    if has_fts {
        let mut stmt = conn.prepare(
            "SELECT repo, hash, body, author, date FROM fts_commits WHERE fts_commits MATCH ?1 LIMIT 8",
        )?;
        let rows = stmt.query_map(params![fts_query(q)], |r| {
            Ok(CommitHit {
                repo: r.get(0)?,
                hash: r.get(1)?,
                message: r.get(2)?,
                author: r.get(3)?,
                date: r.get(4)?,
            })
        })?;
        for r in rows {
            out.push(r?);
        }
    } else {
        let like = format!("%{}%", q);
        let mut stmt = conn.prepare(
            "SELECT repo, hash, message, author, date FROM commits WHERE message LIKE ?1 LIMIT 8",
        )?;
        let rows = stmt.query_map(params![like], |r| {
            Ok(CommitHit {
                repo: r.get(0)?,
                hash: r.get(1)?,
                message: r.get(2)?,
                author: r.get(3)?,
                date: r.get(4)?,
            })
        })?;
        for r in rows {
            out.push(r?);
        }
    }
    Ok(out)
}

pub fn get_ticket(conn: &Connection, id: &str, rules: &Rules) -> Result<TicketDetail> {
    let (title, summary, status, reporter, component, created, historical_issue) = conn.query_row(
        "SELECT title, summary, status, reporter, component, created, historical_issue FROM tickets WHERE id = ?1",
        params![id],
        |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, String>(4)?,
                r.get::<_, String>(5)?,
                r.get::<_, String>(6)?,
            ))
        },
    )?;

    let mut repos: Vec<RepoChange> = Vec::new();
    let mut stmt = conn.prepare(
        "SELECT repo, path, lines_added, lines_removed FROM ticket_files WHERE ticket_id = ?1 ORDER BY repo, path",
    )?;
    let rows = stmt.query_map(params![id], |r| {
        Ok((
            r.get::<_, String>(0)?,
            FileChange {
                path: r.get(1)?,
                lines_added: r.get(2)?,
                lines_removed: r.get(3)?,
            },
        ))
    })?;
    for row in rows {
        let (repo, file) = row?;
        match repos.iter_mut().find(|r| r.repo == repo) {
            Some(r) => r.files.push(file),
            None => repos.push(RepoChange {
                repo,
                files: vec![file],
            }),
        }
    }

    let mut pipelines = Vec::new();
    let mut stmt = conn.prepare(
        "SELECT name, status, last_run FROM pipelines WHERE ticket_id = ?1 ORDER BY last_run DESC",
    )?;
    let rows = stmt.query_map(params![id], |r| {
        Ok(PipelineInfo {
            name: r.get(0)?,
            status: r.get(1)?,
            last_run: r.get(2)?,
        })
    })?;
    for r in rows {
        pipelines.push(r?);
    }

    let mut notices = Vec::new();
    let mut stmt = conn.prepare("SELECT label FROM notices WHERE ticket_id = ?1")?;
    let rows = stmt.query_map(params![id], |r| r.get::<_, String>(0))?;
    for r in rows {
        notices.push(r?);
    }

    let mut factors = Vec::new();
    let mut stmt = conn.prepare("SELECT factor FROM signals WHERE ticket_id = ?1")?;
    let rows = stmt.query_map(params![id], |r| r.get::<_, String>(0))?;
    for r in rows {
        factors.push(r?);
    }
    let priority = priority::assess(rules, &factors);

    let similar = similar_tickets(conn, id, &title)?;
    let saved: bool = conn
        .query_row("SELECT 1 FROM saved WHERE ticket_id = ?1", params![id], |_| Ok(true))
        .optional()?
        .unwrap_or(false);

    Ok(TicketDetail {
        id: id.to_string(),
        title,
        summary,
        status,
        reporter,
        component,
        created,
        repos,
        pipelines,
        notices,
        similar,
        priority,
        saved,
        historical_issue,
    })
}

fn similar_tickets(conn: &Connection, id: &str, title: &str) -> Result<Vec<TicketSummary>> {
    let mut out = Vec::new();
    if fts_available(conn) {
        let stop = ["the", "and", "for", "with", "from", "issue", "update", "changes", "change"];
        let terms: Vec<String> = title
            .split_whitespace()
            .map(|w| w.trim_matches(|c: char| !c.is_alphanumeric() && c != '_').to_lowercase())
            .filter(|w| w.len() > 2 && !stop.contains(&w.as_str()))
            .map(|w| format!("\"{}\"", w))
            .collect();
        if !terms.is_empty() {
            let mut stmt = conn.prepare(
                "SELECT ticket_id, bm25(fts) FROM fts WHERE fts MATCH ?1 AND ticket_id != ?2 ORDER BY bm25(fts) LIMIT 5",
            )?;
            let rows = stmt.query_map(params![terms.join(" OR "), id], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, f64>(1)?))
            })?;
            for row in rows {
                let (tid, rank) = row?;
                if let Some(t) = summary_row(conn, &tid, -rank)? {
                    out.push(t);
                }
            }
        }
    }
    Ok(out)
}

pub fn record_recent(conn: &Connection, query: &str) {
    let q = query.trim();
    if q.is_empty() {
        return;
    }
    let _ = conn.execute(
        "INSERT INTO recent(query, ts) VALUES (?1, strftime('%s','now'))
         ON CONFLICT(query) DO UPDATE SET ts = strftime('%s','now')",
        params![q],
    );
    let _ = conn.execute(
        "DELETE FROM recent WHERE query NOT IN (SELECT query FROM recent ORDER BY ts DESC LIMIT 12)",
        [],
    );
}

pub fn recent_searches(conn: &Connection) -> Result<Vec<String>> {
    let mut stmt = conn.prepare("SELECT query FROM recent ORDER BY ts DESC LIMIT 12")?;
    let rows = stmt.query_map([], |r| r.get(0))?;
    rows.collect()
}

pub fn toggle_saved(conn: &Connection, id: &str) -> Result<bool> {
    let exists: Option<i64> = conn
        .query_row("SELECT 1 FROM saved WHERE ticket_id = ?1", params![id], |r| r.get(0))
        .optional()?;
    if exists.is_some() {
        conn.execute("DELETE FROM saved WHERE ticket_id = ?1", params![id])?;
        Ok(false)
    } else {
        conn.execute(
            "INSERT INTO saved(ticket_id, ts) VALUES (?1, strftime('%s','now'))",
            params![id],
        )?;
        Ok(true)
    }
}

pub fn list_saved(conn: &Connection) -> Result<Vec<TicketSummary>> {
    let mut stmt =
        conn.prepare("SELECT ticket_id FROM saved ORDER BY ts DESC")?;
    let ids: Vec<String> = stmt
        .query_map([], |r| r.get::<_, String>(0))?
        .collect::<Result<_>>()?;
    let mut out = Vec::new();
    for id in ids {
        if let Some(t) = summary_row(conn, &id, 0.0)? {
            out.push(t);
        }
    }
    Ok(out)
}

pub fn insert_ticket_full(
    conn: &Connection,
    id: &str,
    title: &str,
    summary: &str,
    status: &str,
    reporter: &str,
    component: &str,
    created: &str,
    historical_issue: &str,
) -> Result<()> {
    conn.execute(
        "INSERT OR REPLACE INTO tickets(id, title, summary, status, reporter, component, created, historical_issue)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![id, title, summary, status, reporter, component, created, historical_issue],
    )?;
    Ok(())
}

pub fn import_file(conn: &Connection, path: &str) -> Result<ImportResult> {
    let content = std::fs::read_to_string(path)
        .map_err(|e| rusqlite::Error::InvalidParameterName(e.to_string()))?;
    let lower = path.to_lowercase();
    let count = if lower.ends_with(".json") {
        import_json(conn, &content)?
    } else {
        import_csv(conn, &content)?
    };
    conn.execute(
        "INSERT INTO sources(kind, path, items, imported_at) VALUES (?1, ?2, ?3, datetime('now'))",
        params![
            if lower.ends_with(".json") { "JSON export" } else { "CSV export" },
            path,
            count
        ],
    )?;
    Ok(ImportResult {
        imported: count,
        kind: if lower.ends_with(".json") { "json".into() } else { "csv".into() },
    })
}

fn import_json(conn: &Connection, content: &str) -> Result<i64> {
    let items: Vec<serde_json::Value> = serde_json::from_str(content)
        .map_err(|e| rusqlite::Error::InvalidParameterName(format!("invalid JSON: {e}")))?;
    let mut n = 0;
    for item in items {
        let get = |k: &str| item.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string();
        let id = get("id");
        if id.is_empty() {
            continue;
        }
        let status = get("status");
        let status = if status.is_empty() { "Open".to_string() } else { status };
        insert_ticket_full(
            conn,
            &id,
            &get("title"),
            &get("summary"),
            &status,
            &get("reporter"),
            &get("component"),
            &get("created"),
            &get("historical_issue"),
        )?;
        if let Some(arr) = item.get("signals").and_then(|v| v.as_array()) {
            for s in arr {
                if let Some(f) = s.as_str() {
                    conn.execute(
                        "INSERT INTO signals(ticket_id, factor) VALUES (?1, ?2)",
                        params![id, f],
                    )?;
                }
            }
        }
        reindex_ticket(conn, &id)?;
        n += 1;
    }
    Ok(n)
}

fn import_csv(conn: &Connection, content: &str) -> Result<i64> {
    let mut n = 0;
    for (i, line) in content.lines().enumerate() {
        if i == 0 || line.trim().is_empty() {
            continue; // header
        }
        let cols: Vec<&str> = line.split(',').map(|c| c.trim()).collect();
        if cols.len() < 2 || cols[0].is_empty() {
            continue;
        }
        let get = |i: usize| cols.get(i).copied().unwrap_or("");
        insert_ticket_full(
            conn,
            get(0),
            get(1),
            get(2),
            if get(3).is_empty() { "Open" } else { get(3) },
            get(4),
            get(5),
            get(6),
            "",
        )?;
        reindex_ticket(conn, get(0))?;
        n += 1;
    }
    Ok(n)
}

pub fn list_sources(conn: &Connection) -> Result<Vec<SourceInfo>> {
    let mut stmt = conn.prepare(
        "SELECT kind, path, items, imported_at FROM sources ORDER BY imported_at DESC",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok(SourceInfo {
            kind: r.get(0)?,
            path: r.get(1)?,
            items: r.get(2)?,
            imported_at: r.get(3)?,
        })
    })?;
    rows.collect()
}

pub fn list_tickets(conn: &Connection) -> Result<Vec<TicketSummary>> {
    let mut stmt = conn.prepare("SELECT id FROM tickets ORDER BY created DESC")?;
    let ids: Vec<String> = stmt
        .query_map([], |r| r.get::<_, String>(0))?
        .collect::<Result<_>>()?;
    let mut out = Vec::new();
    for id in ids {
        if let Some(t) = summary_row(conn, &id, 0.0)? {
            out.push(t);
        }
    }
    Ok(out)
}

pub fn list_all_pipelines(conn: &Connection) -> Result<Vec<PipelineRow>> {
    let mut stmt = conn.prepare(
        "SELECT ticket_id, name, status, last_run FROM pipelines ORDER BY last_run DESC",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok(PipelineRow {
            ticket_id: r.get(0)?,
            name: r.get(1)?,
            status: r.get(2)?,
            last_run: r.get(3)?,
        })
    })?;
    rows.collect()
}

pub fn list_changes(conn: &Connection) -> Result<Vec<ChangeRow>> {
    let mut stmt = conn.prepare(
        "SELECT tf.ticket_id, tf.repo, tf.path, tf.lines_added, tf.lines_removed
         FROM ticket_files tf JOIN tickets t ON t.id = tf.ticket_id
         ORDER BY t.created DESC, tf.repo, tf.path",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok(ChangeRow {
            ticket_id: r.get(0)?,
            repo: r.get(1)?,
            path: r.get(2)?,
            lines_added: r.get(3)?,
            lines_removed: r.get(4)?,
        })
    })?;
    rows.collect()
}
