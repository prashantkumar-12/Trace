# TRACE

A small desktop app for answering the question I kept asking at work: *"has someone already dealt with something like this?"*

You type what you're working on (a ticket ID, a table name, a column, a pipeline) and TRACE pulls together the old tickets, code changes and pipeline runs that look related. It runs entirely on your machine. No server, no cloud sync, no telemetry.

![Search results](docs/screenshots/search.png)

## Why I built it

As a data engineer, picking up a new ticket usually meant an hour of digging before writing any code. Search the ticket tracker for similar work, find the commits, work out which repos were touched, check whether the pipeline failed last time and why. The answers were all there, just spread across four tools and a few people's memories.

TRACE puts that history in one local index so the first ten minutes of a ticket give you the context instead of the first afternoon.

## What it does

- **One search box across tickets, code and pipelines.** Full-text search with SQLite FTS5, with a plain `LIKE` fallback for queries FTS can't parse.
- **A summary of what you're walking into.** The closest past ticket, the repos likely involved, things worth noticing (new columns, backfills, reprocess SQL) and the last time something similar changed.
- **Ticket view with the full trail.** Files changed per repo with line counts, related pipeline runs, any historical issue that bit someone before, and similar work.
- **Suggested priority with the evidence behind it.** See below.
- **Local git indexing.** Point it at a repository and it reads commit messages, authors and dates through your local `git`. Nothing is uploaded.
- **Import tickets** from a JSON or CSV export.
- Light and dark mode, saved tickets, recent searches, keyboard shortcuts.

![Ticket view](docs/screenshots/ticket.png)

## Priority suggestions

I didn't want a black box guessing priorities, so the scoring is deliberately boring: a list of impact signals, each worth a fixed number of points, and thresholds for P1 to P4. Same input, same output, every time.

```json
"production_pipeline_failed": { "label": "Production pipeline failed", "points": 20 },
"data_delayed":               { "label": "Important dataset incomplete or delayed", "points": 15 },
"workaround_available":       { "label": "Workaround available", "points": -10 },
"documentation_only":         { "label": "Documentation-only change", "points": -40 }
```

A few choices worth calling out:

- **Wording doesn't count.** "URGENT" or "ASAP" in a ticket adds nothing. Only recorded impact does.
- **It shows its working.** Click the badge and you get the exact evidence and score.
- **Not enough evidence means "Priority unclear"**, not a made-up answer.
- **The rules live in a JSON file**, so a team can tune weights and thresholds without rebuilding the app.
- It only ever *suggests*. It never writes back to your ticket tracker.

![Priority evidence](docs/screenshots/priority-evidence.png)

## Tech

| Part | Choice | Why |
|---|---|---|
| Desktop shell | Tauri 2 | Small binary, native window, Rust backend |
| Backend | Rust | Fast indexing and file walking |
| Frontend | React + TypeScript | Typed UI that's safe to refactor |
| Storage | SQLite (bundled) | One file, zero setup |
| Search | SQLite FTS5 | Full-text search without running a search server |

The whole thing is designed to stay local and dependency-free. The moment a tool like this needs a server, someone has to own it.

## Running it

You'll need:

- Node.js 18 or newer
- Rust stable from [rustup.rs](https://rustup.rs)
- **Windows:** Visual Studio Build Tools with the "Desktop development with C++" workload
- **macOS:** Xcode Command Line Tools (`xcode-select --install`)
- **Linux:** the [Tauri system packages](https://v2.tauri.app/start/prerequisites/#linux)

Then:

```
npm install
npm run tauri dev
```

The first run compiles the Rust side and takes a few minutes. After that it's quick.

To build an installer:

```
npm run tauri build
```

You'll find the output under `src-tauri/target/release/bundle/` (`.msi` / `.exe` on Windows, `.app` / `.dmg` on macOS). Builds aren't code-signed, so Windows SmartScreen or macOS Gatekeeper will warn on first launch.

Run the tests with:

```
cd src-tauri
cargo test
```

## Demo data

The app ships with a small set of **fictional** tickets, repos and pipelines (an imaginary sales and catalogue warehouse) so you can try it straight away. Try searching for `orders discount`, `product_id` or `DATA-142`.

To start from a clean slate, delete `trace.db` from the app data folder:

- Windows: `%APPDATA%\com.trace.engineering\`
- macOS: `~/Library/Application Support/com.trace.engineering/`
- Linux: `~/.local/share/com.trace.engineering/`

`priority_rules.json` lives in the same folder.

## Importing your own tickets

Go to **Sources** and pick a file.

- **CSV:** `id,title,summary,status,reporter,component,created`
- **JSON:** an array of objects with the same fields, plus an optional `signals` array using keys from `priority_rules.json`

There's an example in [`sample-data/tickets-sample.json`](sample-data/tickets-sample.json).

## Project layout

```
src/                    React frontend
  components/           Screens and UI pieces
  lib/api.ts            Calls into the Rust backend
src-tauri/
  src/db.rs             Schema, search and queries
  src/priority.rs       Scoring engine (with tests)
  src/gitscan.rs        Local git commit indexing
  src/seed.rs           Fictional demo data
  priority_rules.json   Default scoring rules
```

## What's next

- Index a whole folder of repositories in one go
- Import file changes and pipeline runs directly, not just tickets
- Pull pipeline history from an Airflow metadata export
- A timeline view showing how a table or pipeline changed over time

## Screenshots

| Dark mode | Ticket view |
|---|---|
| ![Dark mode](docs/screenshots/dark-mode.png) | ![Ticket](docs/screenshots/ticket.png) |

## License

MIT
