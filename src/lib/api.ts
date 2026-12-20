import { invoke } from "@tauri-apps/api/core";
import type {
  ChangeRow,
  ImportResult,
  PipelineRow,
  SearchResponse,
  SourceInfo,
  TicketDetail,
  TicketSummary,
} from "../types";

export const api = {
  search: (query: string) => invoke<SearchResponse>("search", { query }),
  getTicket: (id: string) => invoke<TicketDetail>("get_ticket", { id }),
  recentSearches: () => invoke<string[]>("recent_searches"),
  toggleSaved: (id: string) => invoke<boolean>("toggle_saved", { id }),
  listSaved: () => invoke<TicketSummary[]>("list_saved"),
  importFile: (path: string) => invoke<ImportResult>("import_file", { path }),
  scanRepo: (path: string) => invoke<ImportResult>("scan_repo", { path }),
  listTickets: () => invoke<TicketSummary[]>("list_tickets"),
  listPipelines: () => invoke<PipelineRow[]>("list_pipelines"),
  listChanges: () => invoke<ChangeRow[]>("list_changes"),
  listSources: () => invoke<SourceInfo[]>("list_sources"),
  getRules: () => invoke<string>("get_rules"),
  rulesFilePath: () => invoke<string>("rules_file_path"),
};
