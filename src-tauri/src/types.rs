use serde::Serialize;

#[derive(Serialize, Clone)]
pub struct TicketSummary {
    pub id: String,
    pub title: String,
    pub status: String,
    pub created: String,
    pub repos: Vec<String>,
    pub repo_count: i64,
    pub score: f64,
}

#[derive(Serialize)]
pub struct RepoChange {
    pub repo: String,
    pub files: Vec<FileChange>,
}

#[derive(Serialize)]
pub struct FileChange {
    pub path: String,
    pub lines_added: i64,
    pub lines_removed: i64,
}

#[derive(Serialize)]
pub struct PipelineInfo {
    pub name: String,
    pub status: String,
    pub last_run: String,
}

#[derive(Serialize)]
pub struct CommitHit {
    pub repo: String,
    pub hash: String,
    pub message: String,
    pub author: String,
    pub date: String,
}

#[derive(Serialize)]
pub struct SearchResponse {
    pub tickets: Vec<TicketSummary>,
    pub repo_summary: Vec<RepoCount>,
    pub notices: Vec<String>,
    pub commits: Vec<CommitHit>,
    pub total: usize,
}

#[derive(Serialize)]
pub struct RepoCount {
    pub repo: String,
    pub count: i64,
}

#[derive(Serialize)]
pub struct PriorityResult {
    pub level: Option<String>,
    pub label: String,
    pub score: i64,
    pub confidence: Option<i64>,
    pub evidence: Vec<String>,
}

#[derive(Serialize)]
pub struct TicketDetail {
    pub id: String,
    pub title: String,
    pub summary: String,
    pub status: String,
    pub reporter: String,
    pub component: String,
    pub created: String,
    pub repos: Vec<RepoChange>,
    pub pipelines: Vec<PipelineInfo>,
    pub notices: Vec<String>,
    pub similar: Vec<TicketSummary>,
    pub priority: PriorityResult,
    pub saved: bool,
    pub historical_issue: String,
}

#[derive(Serialize)]
pub struct ImportResult {
    pub imported: i64,
    pub kind: String,
}

#[derive(Serialize)]
pub struct SourceInfo {
    pub kind: String,
    pub path: String,
    pub items: i64,
    pub imported_at: String,
}

#[derive(Serialize)]
pub struct PipelineRow {
    pub ticket_id: String,
    pub name: String,
    pub status: String,
    pub last_run: String,
}

#[derive(Serialize)]
pub struct ChangeRow {
    pub ticket_id: String,
    pub repo: String,
    pub path: String,
    pub lines_added: i64,
    pub lines_removed: i64,
}
