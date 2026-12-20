use std::process::Command;

use rusqlite::{params, Connection, Result};

use crate::types::ImportResult;

/// Scans a local git repository: commit messages, authors and dates only.
/// Nothing leaves the machine; this shells out to the local `git` binary.
pub fn scan_repo(conn: &Connection, path: &str) -> Result<ImportResult> {
    let repo_name = std::path::Path::new(path)
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| path.to_string());

    let output = Command::new("git")
        .args([
            "-C",
            path,
            "log",
            "--pretty=%H%x1f%s%x1f%an%x1f%ad",
            "--date=short",
            "-n",
            "500",
        ])
        .output()
        .map_err(|e| rusqlite::Error::InvalidParameterName(format!("git not available: {e}")))?;

    if !output.status.success() {
        return Err(rusqlite::Error::InvalidParameterName(format!(
            "not a git repository: {path}"
        )));
    }

    conn.execute("DELETE FROM commits WHERE repo = ?1", params![repo_name])?;
    let has_fts = conn.prepare("SELECT count(*) FROM fts_commits").is_ok();
    if has_fts {
        conn.execute("DELETE FROM fts_commits WHERE repo = ?1", params![repo_name])?;
    }

    let text = String::from_utf8_lossy(&output.stdout);
    let mut count = 0i64;
    for line in text.lines() {
        let parts: Vec<&str> = line.split('\u{1f}').collect();
        if parts.len() != 4 {
            continue;
        }
        let (hash, message, author, date) = (parts[0], parts[1], parts[2], parts[3]);
        conn.execute(
            "INSERT INTO commits(repo, hash, message, author, date) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![repo_name, hash, message, author, date],
        )?;
        if has_fts {
            conn.execute(
                "INSERT INTO fts_commits(repo, hash, author, date, body) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![repo_name, hash, author, date, message],
            )?;
        }
        count += 1;
    }

    conn.execute(
        "INSERT INTO sources(kind, path, items, imported_at) VALUES ('Git repository', ?1, ?2, datetime('now'))",
        params![path, count],
    )?;

    Ok(ImportResult {
        imported: count,
        kind: "git".into(),
    })
}
