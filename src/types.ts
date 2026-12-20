export interface TicketSummary {
  id: string;
  title: string;
  status: string;
  created: string;
  repos: string[];
  repo_count: number;
  score: number;
}

export interface FileChange {
  path: string;
  lines_added: number;
  lines_removed: number;
}

export interface RepoChange {
  repo: string;
  files: FileChange[];
}

export interface PipelineInfo {
  name: string;
  status: string;
  last_run: string;
}

export interface CommitHit {
  repo: string;
  hash: string;
  message: string;
  author: string;
  date: string;
}

export interface RepoCount {
  repo: string;
  count: number;
}

export interface SearchResponse {
  tickets: TicketSummary[];
  repo_summary: RepoCount[];
  notices: string[];
  commits: CommitHit[];
  total: number;
}

export interface PriorityResult {
  level: string | null;
  label: string;
  score: number;
  confidence: number | null;
  evidence: string[];
}

export interface TicketDetail {
  id: string;
  title: string;
  summary: string;
  status: string;
  reporter: string;
  component: string;
  created: string;
  repos: RepoChange[];
  pipelines: PipelineInfo[];
  notices: string[];
  similar: TicketSummary[];
  priority: PriorityResult;
  saved: boolean;
  historical_issue: string;
}

export interface ImportResult {
  imported: number;
  kind: string;
}

export interface SourceInfo {
  kind: string;
  path: string;
  items: number;
  imported_at: string;
}

export interface PipelineRow {
  ticket_id: string;
  name: string;
  status: string;
  last_run: string;
}

export interface ChangeRow {
  ticket_id: string;
  repo: string;
  path: string;
  lines_added: number;
  lines_removed: number;
}

export type Screen =
  | { name: "home"; query?: string }
  | { name: "ticket"; id: string }
  | { name: "tickets" }
  | { name: "pipelines" }
  | { name: "changes" }
  | { name: "alerts" }
  | { name: "sources" }
  | { name: "settings" }
  | { name: "saved" };
