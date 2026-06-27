# Building Loom: A Native macOS Workspace in Rust

*June 27, 2026*

I wanted a Notion-like workspace that ran natively on my MacBook — no Electron, no cloud dependency, just fast local-first software that respected my privacy. So I built Loom.

This is the story of what I built, why I chose what I did, and what I learned along the way.

## The Goal

A productivity workspace combining:
- Rich document editing (16 block types, inline formatting)
- Database tables (custom properties, inline editing)
- Book publishing (Writebook-style chapters, covers, public reader)
- Full-text search with relevance ranking
- Backlinks and wiki-style linking
- AI integration (Ollama, OpenAI, Anthropic)
- Real-time multi-tab sync
- Both a terminal UI and a web GUI

All running locally. No cloud. No Electron. Apple Silicon native.

## Why Rust?

The core engine is Rust. Every feature — storage, search, CRDT, AI — lives in a single Rust library. Both the TUI and the web GUI are just frontends that call into the same core.

This was the single best architectural decision. I've maintained systems where business logic was duplicated across a JavaScript frontend and a Python backend, and I wanted none of that. With Rust, one `Storage::search_pages()` method powers search in both the terminal and the browser.

The compile-time guarantees are a nice bonus. When the borrow checker says my CRDT merge is correct, I actually believe it.

## SQLite + FTS5: The Only Database You Need

For a local-first desktop app, SQLite is the answer. WAL mode means reads never block writes. The `bundled` feature in rusqlite means zero system dependencies — my binary is self-contained.

FTS5 was a revelation. The BM25 ranking algorithm gives me relevance scoring out of the box, and the `porter` tokenizer handles stemming. I added triggers to keep the FTS index in sync automatically:

```sql
CREATE TRIGGER pages_au AFTER UPDATE ON pages BEGIN
    INSERT INTO pages_fts(pages_fts, rowid, title, content)
    VALUES('delete', old.rowid, old.title, old.content);
    INSERT INTO pages_fts(rowid, title, content)
    VALUES (new.rowid, new.title, new.content);
END;
```

This means every page update is instantly searchable — no background jobs, no indexing delays.

## The Frontend: Zero Dependencies

The web frontend is a single HTML file — 1300 lines of vanilla CSS and JavaScript with zero dependencies. No React, no Vue, no npm, no build step. It's embedded in the Rust binary via `include_str!`:

```rust
async fn index_html() -> impl IntoResponse {
    Html(include_str!("../../webui/index.html"))
}
```

Drag-and-drop block reordering, a slash command menu, inline formatting toolbar, undo/redo with 50 levels — all in vanilla JS. The entire frontend is one file that loads instantly because there's nothing to load.

## Ratatui: Terminal UI Done Right

The terminal UI uses Ratatui (the community fork of tui-rs) with crossterm for cross-platform terminal control. Split-pane layout — 25% sidebar with page navigation, 75% editor area. Keyboard-driven navigation with vim-like efficiency.

Running `loom-tui` gives you the same editing experience as the web GUI, right in your terminal. No browser needed.

## Writebook-Style Book Publishing

I recently discovered Writebook by 37signals and loved the concept — instantly publish books on the web. I added the same capability to Loom:

- Books with chapters (child pages with position ordering)
- Cover images stored as base64 data URLs
- A publish/unpublish toggle
- A public reader at `/book/{id}` with a clean, typography-focused HTML view
- Drag-to-reorder chapters
- Co-author invites with token-based access

The reader view is server-rendered HTML with CSS that looks great on mobile and desktop. When a book is unpublished, the endpoint returns 404. Simple, secure, no build step.

## Lessons Learned

**1. Rust for everything.** Having one language for the whole backend eliminated an entire class of bugs. The same `search_pages` function serves the TUI, the web API, and the Swift bridge.

**2. SQLite scales.** I was worried about performance with complex queries, but SQLite with WAL mode and proper indexing handles everything I throw at it. FTS5 search returns in single-digit milliseconds.

**3. Vanilla JS is enough.** For a single-user productivity tool, you don't need a framework. One HTML file, one JavaScript context, no build step. The app loads instantly and the code is easy to understand.

**4. Embedded assets are elegant.** Including the frontend in the binary means deployment is copying one file. No static file server, no CDN, no dependency issues.

**5. Feature gates work.** The TUI and web GUI are both optional features. The core library has zero dependency on either. The SwiftUI shell is an entirely optional add-on via C FFI.

## What's Next

- **WebSocket real-time collaboration** — already implemented, enables multi-tab sync
- **SwiftUI native app** — blocked on Xcode availability for macro compilation
- **Plugins** — WASM-based plugin system for custom block types
- **Encryption** — local database encryption via SQLite SEE

## Try It

```bash
git clone git@github.com:irfan/loom.git
cd Loom/RustEngine
cargo run --bin loom-web
# Open http://127.0.0.1:8080
```

The code is on GitHub at [github.com/irfan/loom](https://github.com/irfan/loom). MIT licensed. Built with Rust on Apple Silicon.
