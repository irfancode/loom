# ◈ Loom

**A native macOS productivity workspace** combining documents, databases, books, whiteboards, and AI — optimized for Apple Silicon.

```
  ┌──────────────────────────────────────────────────┐
  │  ◈ Loom                          📄 New 🗄️ DB 📖 Book │
  │  ─────────                                          │
  │  ★ Favorites                                       │
  │    ⭐ My Project                                    │
  │                                                     │
  │  All Pages                     📝 Meeting Notes     │
  │    📄 Welcome                   # Meeting Notes     │
  │    📖 My Book                                      │
  │    🗄️ Database                   **Date:**          │
  │                               **Attendees:**        │
  │                                  ────────────      │
  │                               ## Agenda             │
  │                                  - Item 1          │
  │                                  - Item 2          │
  │                                                     │
  │                 0 words  0 chars                    │
  └──────────────────────────────────────────────────┘
```

No Electron. No cloud dependency. Local-first SQLite storage with a Rust core, Terminal UI, and web GUI.

---

## Features

### 📝 Rich Document Editor
- **16 block types**: text, H1–H3, bullet, numbered, todo, toggle, callout, code, quote, divider, image, file, bookmark, equation
- **Inline formatting**: bold, italic, underline, strikethrough, code, links, highlights, text color
- **Drag-and-drop** block reordering
- **Markdown shortcuts**: `#` → H1, `-` → bullet, `[]` → todo, etc.
- **Slash command menu** (`/`) for quick block insertion
- **@-mention** page links (`[[Page Name]]`)
- **Multi-block selection** (Shift+click), duplicate (Cmd+D), move (Cmd+Shift+↑/↓)
- **Undo/redo** (50 levels), **find & replace**, **word count**
- **Block coloring** (10 background colors)

### 🗄️ Database Tables
- Custom properties: text, number, select, multi-select, date, checkbox
- Add/remove rows and columns inline
- JSON schema stored per-database

### 📖 Book Publishing (Writebook-style)
- Create books with chapters (child pages with ordering)
- **Cover images** (base64 upload)
- **Publish/unpublish** toggle
- **Public reader** at `/book/{id}` — clean HTML with table of contents
- **Drag reorder** chapters
- **Co-author invites** with role-based tokens

### 🔍 Full-Text Search
- **FTS5** full-text indexing on pages and blocks
- BM25 relevance ranking with Porter tokenizer
- Auto-synced via SQLite triggers
- Combined page + block results with snippet context
- Scoped search within a page

### ⭐ Favorites & Tags
- Star pages for quick access
- Tag pages with hierarchical tag browser
- Filter by tag across all pages

### 🔗 Backlinks
- Automatic `[[wiki link]]` parsing
- Bidirectional link tracking
- Backlinks panel in the editor

### 🌐 Real-Time Sync
- WebSocket broadcast of all mutations
- Multi-tab collaboration (same server)
- Auto-reconnect with 2s backoff

### 📤 Markdown Import/Export
- Export any page to Markdown
- Import `.md` files as pages
- Round-trip preservation of block structure

### 🧩 Page Templates
- Meeting Notes, Project Tracker, Daily Journal, Book Notes
- Pre-built block structures
- One-click creation from template picker

### 🤖 AI Integration (BYO API Key)
- **Ollama** (local, free)
- **OpenAI** (GPT-4, etc.)
- **Anthropic** (Claude)
- Provider abstraction — swap providers via config

---

## Architecture

```
┌─────────────────────────────────────────────────────┐
│                      Loom                            │
│  ┌──────────┐  ┌──────────┐  ┌───────────────────┐  │
│  │  TUI      │  │  Web GUI  │  │  SwiftUI Shell    │  │
│  │ (Ratatui) │  │ (Axum +   │  │  (optional,       │  │
│  │           │  │  vanilla  │  │   needs Xcode)    │  │
│  │           │  │  HTML/JS) │  │                   │  │
│  └─────┬─────┘  └─────┬────┘  └────────┬──────────┘  │
│        │              │                │             │
│  ┌─────┴──────────────┴────────────────┴──────────┐  │
│  │               Rust Core Engine                  │  │
│  │  ┌────────┐ ┌──────┐ ┌───────┐ ┌──────────┐   │  │
│  │  │Storage │ │Search│ │CRDT  │ │   AI     │   │  │
│  │  │(SQLite)│ │(FTS5)│ │(Ops) │ │(Ollama,  │   │  │
│  │  │        │ │      │ │      │ │ OpenAI…) │   │  │
│  │  └────────┘ └──────┘ └──────┘ └──────────┘   │  │
│  └───────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────┘
```

**Key decisions:**
- **Rust core** serves both TUI and Web GUI — no duplicated logic
- **Axum** for the web server with tower middleware ecosystem
- **SQLite WAL mode** with bundled rusqlite, FTS5 for search
- **C FFI bridge** (`#[no_mangle]` extern "C") for optional SwiftUI shell
- **No Electron** — native TUI via Ratatui + crossterm
- **Single-page frontend** — zero npm dependencies, embedded via `include_str!`
- **Local-first** — all data in `~/.loom/data/loom.db`

---

## Quick Start

```bash
# Option 1: Web GUI (recommended)
cd RustEngine
cargo run --bin loom-web
# Open http://127.0.0.1:8080

# Option 2: Terminal UI
cargo run --bin loom-tui

# Option 3: Release build
make release
./dist/loom-v0.2.0-web
```

### Web GUI CLI Options
```bash
cargo run --bin loom-web -- --port 9090
cargo run --bin loom-web -- --host 0.0.0.0
cargo run --bin loom-web -- -d /path/to/data
```

---

## API Overview

All REST endpoints under `/api/`:

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET/POST | `/api/pages` | List / create pages |
| GET/PUT/DELETE | `/api/pages/{id}` | Read / update / delete page |
| GET | `/api/pages/{id}/markdown` | Export as Markdown |
| GET | `/api/search?q=` | Full-text search (FTS5) |
| GET/POST | `/api/pages/{id}/favorite` | Toggle favorite |
| GET/POST/DELETE | `/api/pages/{id}/tags` | Manage tags |
| GET/POST | `/api/pages/{id}/blocks` | List / create blocks |
| PUT/DELETE | `/api/pages/{id}/blocks/{bid}` | Update / delete block |
| POST | `/api/pages/{id}/blocks/reorder` | Reorder blocks |
| GET/POST | `/api/pages/{id}/rows` | Database rows |
| GET/PUT | `/api/pages/{id}/schema` | Database schema |
| GET | `/api/pages/{id}/backlinks` | Linked pages |
| GET/POST | `/api/books` | Book library |
| GET/POST | `/api/books/{id}/chapters` | Chapter management |
| POST | `/api/books/{id}/chapters/reorder` | Reorder chapters |
| POST | `/api/books/{id}/publish` | Toggle publish |
| PUT | `/api/books/{id}/cover` | Set cover image |
| GET/POST/DELETE | `/api/books/{id}/invites` | Co-author invites |
| GET | `/api/templates` | List page templates |
| GET | `/api/ws` | WebSocket sync |
| GET | `/book/{id}` | Public reader view |

---

## Project Structure

```
Loom/
├── RustEngine/              # Rust workspace
│   ├── Cargo.toml           # Dependencies (no npm/pip)
│   ├── Makefile             # Build, test, install, release
│   ├── src/
│   │   ├── lib.rs           # Crate root, workspace init
│   │   ├── storage.rs       # SQLite backend (FTS5, CRUD, migration)
│   │   ├── search.rs        # Full-text + fuzzy search
│   │   ├── markdown.rs      # Block parser/emitter
│   │   ├── crdt.rs          # Op-based CRDT
│   │   ├── ai.rs            # AI provider abstraction
│   │   ├── ffi.rs           # C FFI exports for Swift bridge
│   │   ├── tui/             # Ratatui terminal UI
│   │   ├── web/             # Axum REST API + WebSocket
│   │   └── bin/             # Binary entrypoints
│   └── webui/
│       └── index.html       # Single-page frontend (vanilla JS)
├── Package.swift            # Swift Package Manager (optional)
└── .gitignore
```

---

## Building from Source

### Prerequisites
- **Rust 1.96.0+** (install via [rustup](https://rustup.rs/))
- macOS Sequoia 15.0+ (Apple Silicon)

### Commands
```bash
cd RustEngine

# Build everything (TUI + Web)
cargo build --release

# Run tests (40+ tests)
cargo test

# Run with custom data directory
cargo run --bin loom-web -- -d /tmp/loom-data

# Install to /usr/local/bin
make install

# Build release artifacts
make release
```

### Binary sizes (release, stripped)
```
loom-web:   ~12MB  (static binary, no runtime deps)
loom-tui:   ~8MB   (terminal-only, no HTTP deps)
```

### Optional: SwiftUI Shell
The `Package.swift` defines 5 SPM targets for a native macOS app:
- `CLoomEngine` — C FFI bindings
- `LoomCore` — Swift wrapper
- `LoomEditor` — Editor views
- `LoomUI` — Full window management
- `LoomApp` — App delegate

Requires Xcode.app (not just CLT) due to SwiftUI macro plugins.

---

## Tech Stack

| Component | Technology |
|-----------|-----------|
| **Core language** | Rust 1.96.0 (edition 2024) |
| **Storage** | SQLite via rusqlite 0.40 (bundled, WAL mode, FTS5) |
| **Web server** | Axum 0.8 with tower-http middleware |
| **TUI** | Ratatui 0.29 + crossterm 0.28 |
| **Frontend** | Vanilla HTML/CSS/JS (zero deps, ~1300 lines) |
| **Markdown** | pulldown-cmark 0.13 |
| **AI** | Ollama, OpenAI, Anthropic (BYO key) |
| **Async** | Tokio (multi-threaded) |
| **Serialization** | Serde + serde_json |
| **CRDT** | Custom op-based implementation |
| **Swift bridge** | C FFI (`#[no_mangle]` extern "C") |
| **macOS target** | arm64-apple-macos15.0 |

---

## License

MIT License — see [LICENSE](LICENSE) for details.

Built with Rust + ❤️ on Apple Silicon.
