use anyhow::{Context, Result};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Page {
    pub id: String,
    pub title: String,
    pub content: String,
    pub created_at: String,
    pub updated_at: String,
    pub parent_id: Option<String>,
    pub icon: Option<String>,
    pub page_type: PageType,
    pub favorited: bool,
    pub tags: Vec<String>,
    pub cover_image: Option<String>,
    pub published: bool,
    pub position: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum PageType {
    Document,
    Database,
    Canvas,
    Book,
}

impl PageType {
    pub fn as_str(&self) -> &'static str {
        match self {
            PageType::Document => "document",
            PageType::Database => "database",
            PageType::Canvas => "canvas",
            PageType::Book => "book",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s {
            "database" => PageType::Database,
            "canvas" => PageType::Canvas,
            "book" => PageType::Book,
            _ => PageType::Document,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BookInvite {
    pub id: String,
    pub book_id: String,
    pub email: String,
    pub role: String,
    pub token: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Block {
    pub id: String,
    pub page_id: String,
    pub block_type: String,
    pub content: String,
    pub properties: String,
    pub position: i32,
    pub parent_block_id: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseRow {
    pub id: String,
    pub database_id: String,
    pub properties: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseProperty {
    pub name: String,
    pub property_type: String,
    pub options: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Backlink {
    pub source_page_id: String,
    pub source_page_title: String,
    pub context: String,
}

pub struct Storage {
    conn: Connection,
    data_dir: PathBuf,
}

unsafe impl Send for Storage {}
unsafe impl Sync for Storage {}

impl Storage {
    pub fn open(data_dir: &Path) -> Result<Self> {
        let db_path = data_dir.join("loom.db");
        let conn = Connection::open(&db_path)
            .with_context(|| format!("Failed to open database at {:?}", db_path))?;

        let storage = Self {
            conn,
            data_dir: data_dir.to_path_buf(),
        };
        storage.migrate()?;
        Ok(storage)
    }

    fn migrate(&self) -> Result<()> {
        self.conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS pages (
                id TEXT PRIMARY KEY,
                title TEXT NOT NULL DEFAULT '',
                content TEXT NOT NULL DEFAULT '',
                created_at TEXT NOT NULL DEFAULT (datetime('now')),
                updated_at TEXT NOT NULL DEFAULT (datetime('now')),
                parent_id TEXT,
                icon TEXT,
                page_type TEXT NOT NULL DEFAULT 'document',
                favorited INTEGER NOT NULL DEFAULT 0,
                tags TEXT NOT NULL DEFAULT '',
                database_schema TEXT NOT NULL DEFAULT '{}',
                FOREIGN KEY (parent_id) REFERENCES pages(id)
            );

            CREATE TABLE IF NOT EXISTS database_rows (
                id TEXT PRIMARY KEY,
                database_id TEXT NOT NULL,
                properties TEXT NOT NULL DEFAULT '{}',
                created_at TEXT NOT NULL DEFAULT (datetime('now')),
                updated_at TEXT NOT NULL DEFAULT (datetime('now')),
                FOREIGN KEY (database_id) REFERENCES pages(id)
            );

            CREATE TABLE IF NOT EXISTS page_blocks (
                id TEXT PRIMARY KEY,
                page_id TEXT NOT NULL,
                block_type TEXT NOT NULL DEFAULT 'text',
                content TEXT NOT NULL DEFAULT '',
                properties TEXT NOT NULL DEFAULT '{}',
                position INTEGER NOT NULL DEFAULT 0,
                parent_block_id TEXT,
                created_at TEXT NOT NULL DEFAULT (datetime('now')),
                updated_at TEXT NOT NULL DEFAULT (datetime('now')),
                FOREIGN KEY (page_id) REFERENCES pages(id)
            );

            CREATE TABLE IF NOT EXISTS backlinks (
                source_page_id TEXT NOT NULL,
                target_page_id TEXT NOT NULL,
                context TEXT NOT NULL DEFAULT '',
                PRIMARY KEY (source_page_id, target_page_id),
                FOREIGN KEY (source_page_id) REFERENCES pages(id),
                FOREIGN KEY (target_page_id) REFERENCES pages(id)
            );

            CREATE TABLE IF NOT EXISTS book_invites (
                id TEXT PRIMARY KEY,
                book_id TEXT NOT NULL,
                email TEXT NOT NULL,
                role TEXT NOT NULL DEFAULT 'editor',
                token TEXT NOT NULL UNIQUE,
                created_at TEXT NOT NULL DEFAULT (datetime('now')),
                FOREIGN KEY (book_id) REFERENCES pages(id)
            );

            CREATE INDEX IF NOT EXISTS idx_blocks_page ON page_blocks(page_id);
            CREATE INDEX IF NOT EXISTS idx_rows_database ON database_rows(database_id);
            CREATE INDEX IF NOT EXISTS idx_pages_parent ON pages(parent_id);
            CREATE INDEX IF NOT EXISTS idx_backlinks_target ON backlinks(target_page_id);

            -- FTS5 full-text search indexes
            CREATE VIRTUAL TABLE IF NOT EXISTS pages_fts USING fts5(
                title, content, tokenize='porter unicode61',
                content='pages', content_rowid='rowid'
            );

            CREATE VIRTUAL TABLE IF NOT EXISTS blocks_fts USING fts5(
                content, tokenize='porter unicode61',
                content='page_blocks', content_rowid='rowid'
            );

            -- Triggers to keep FTS indexes in sync
            CREATE TRIGGER IF NOT EXISTS pages_ai AFTER INSERT ON pages BEGIN
                INSERT INTO pages_fts(rowid, title, content) VALUES (new.rowid, new.title, new.content);
            END;

            CREATE TRIGGER IF NOT EXISTS pages_ad AFTER DELETE ON pages BEGIN
                INSERT INTO pages_fts(pages_fts, rowid, title, content) VALUES('delete', old.rowid, old.title, old.content);
            END;

            CREATE TRIGGER IF NOT EXISTS pages_au AFTER UPDATE ON pages BEGIN
                INSERT INTO pages_fts(pages_fts, rowid, title, content) VALUES('delete', old.rowid, old.title, old.content);
                INSERT INTO pages_fts(rowid, title, content) VALUES (new.rowid, new.title, new.content);
            END;

            CREATE TRIGGER IF NOT EXISTS blocks_ai AFTER INSERT ON page_blocks BEGIN
                INSERT INTO blocks_fts(rowid, content) VALUES (new.rowid, new.content);
            END;

            CREATE TRIGGER IF NOT EXISTS blocks_ad AFTER DELETE ON page_blocks BEGIN
                INSERT INTO blocks_fts(blocks_fts, rowid, content) VALUES('delete', old.rowid, old.content);
            END;

            CREATE TRIGGER IF NOT EXISTS blocks_au AFTER UPDATE ON page_blocks BEGIN
                INSERT INTO blocks_fts(blocks_fts, rowid, content) VALUES('delete', old.rowid, old.content);
                INSERT INTO blocks_fts(rowid, content) VALUES (new.rowid, new.content);
            END;

            PRAGMA journal_mode=WAL;
            PRAGMA synchronous=NORMAL;
            PRAGMA foreign_keys=ON;
            ",
        )?;

        // Rebuild FTS indexes on migration (handles existing rows)
        self.conn.execute_batch(
            "INSERT INTO pages_fts(pages_fts) VALUES('rebuild');
             INSERT INTO blocks_fts(blocks_fts) VALUES('rebuild');",
        )?;

        // Migrate legacy tables that might lack new columns
        let has_favorited = self
            .conn
            .prepare("SELECT favorited FROM pages LIMIT 0")
            .is_ok();
        if !has_favorited {
            self.conn
                .execute_batch("ALTER TABLE pages ADD COLUMN favorited INTEGER NOT NULL DEFAULT 0;")?;
        }
        let has_tags = self.conn.prepare("SELECT tags FROM pages LIMIT 0").is_ok();
        if !has_tags {
            self.conn
                .execute_batch("ALTER TABLE pages ADD COLUMN tags TEXT NOT NULL DEFAULT '';")?;
        }
        let has_schema = self
            .conn
            .prepare("SELECT database_schema FROM pages LIMIT 0")
            .is_ok();
        if !has_schema {
            self.conn
                .execute_batch("ALTER TABLE pages ADD COLUMN database_schema TEXT NOT NULL DEFAULT '{}';")?;
        }
        // Book feature columns
        let has_cover = self.conn.prepare("SELECT cover_image FROM pages LIMIT 0").is_ok();
        if !has_cover {
            self.conn.execute_batch(
                "ALTER TABLE pages ADD COLUMN cover_image TEXT;
                 ALTER TABLE pages ADD COLUMN published INTEGER NOT NULL DEFAULT 0;
                 ALTER TABLE pages ADD COLUMN position INTEGER NOT NULL DEFAULT 0;",
            )?;
        }

        Ok(())
    }

    fn row_to_page(&self, row: &rusqlite::Row) -> rusqlite::Result<Page> {
        let tags_str: String = row.get(9)?;
        let tags = if tags_str.is_empty() {
            Vec::new()
        } else {
            tags_str.split(',').map(|s| s.trim().to_string()).collect()
        };
        let cover_image: Option<String> = row.get(10).ok().flatten();
        let published: bool = row.get::<_, i32>(11).unwrap_or(0) != 0;
        let position: i32 = row.get(12).unwrap_or(0);
        Ok(Page {
            id: row.get(0)?,
            title: row.get(1)?,
            content: row.get(2)?,
            created_at: row.get(3)?,
            updated_at: row.get(4)?,
            parent_id: row.get(5)?,
            icon: row.get(6)?,
            page_type: PageType::from_str(row.get::<_, String>(7)?.as_str()),
            favorited: row.get::<_, i32>(8)? != 0,
            tags,
            cover_image,
            published,
            position,
        })
    }

    pub fn create_page(&self, title: &str, page_type: &PageType, parent_id: Option<&str>) -> Result<Page> {
        let id = uuid::Uuid::new_v4().to_string();
        let now = chrono::Utc::now().to_rfc3339();

        // Compute next position for children
        let position = if parent_id.is_some() {
            self.conn
                .query_row::<i32, _, _>(
                    "SELECT COALESCE(MAX(position), -1) + 1 FROM pages WHERE parent_id = ?1",
                    params![parent_id],
                    |row| row.get(0),
                )
                .unwrap_or(0)
        } else {
            0
        };

        self.conn.execute(
            "INSERT INTO pages (id, title, content, created_at, updated_at, parent_id, page_type, position) VALUES (?1, ?2, '', ?3, ?3, ?4, ?5, ?6)",
            params![id, title, now, parent_id, page_type.as_str(), position],
        )?;

        Ok(Page {
            id,
            title: title.to_string(),
            content: String::new(),
            created_at: now.clone(),
            updated_at: now,
            parent_id: parent_id.map(|s| s.to_string()),
            icon: None,
            page_type: page_type.clone(),
            favorited: false,
            tags: Vec::new(),
            cover_image: None,
            published: false,
            position,
        })
    }

    pub fn get_page(&self, id: &str) -> Result<Option<Page>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, title, content, created_at, updated_at, parent_id, icon, page_type, favorited, tags, cover_image, published, position FROM pages WHERE id = ?1",
        )?;

        let mut rows = stmt.query(params![id])?;
        if let Some(row) = rows.next()? {
            Ok(Some(self.row_to_page(row)?))
        } else {
            Ok(None)
        }
    }

    pub fn update_page_content(&self, id: &str, content: &str) -> Result<()> {
        let now = chrono::Utc::now().to_rfc3339();
        self.conn.execute(
            "UPDATE pages SET content = ?1, updated_at = ?2 WHERE id = ?3",
            params![content, now, id],
        )?;
        // Rebuild backlinks for this page
        self.rebuild_backlinks(id)?;
        Ok(())
    }

    pub fn update_page_title(&self, id: &str, title: &str) -> Result<()> {
        let now = chrono::Utc::now().to_rfc3339();
        self.conn.execute(
            "UPDATE pages SET title = ?1, updated_at = ?2 WHERE id = ?3",
            params![title, now, id],
        )?;
        Ok(())
    }

    pub fn update_page_icon(&self, id: &str, icon: Option<&str>) -> Result<()> {
        let now = chrono::Utc::now().to_rfc3339();
        self.conn.execute(
            "UPDATE pages SET icon = ?1, updated_at = ?2 WHERE id = ?3",
            params![icon, now, id],
        )?;
        Ok(())
    }

    pub fn list_pages(&self, parent_id: Option<&str>) -> Result<Vec<Page>> {
        let (query_str, has_parent) = if parent_id.is_some() {
            ("SELECT id, title, content, created_at, updated_at, parent_id, icon, page_type, favorited, tags, cover_image, published, position FROM pages WHERE parent_id = ?1 ORDER BY favorited DESC, updated_at DESC", true)
        } else {
            ("SELECT id, title, content, created_at, updated_at, parent_id, icon, page_type, favorited, tags, cover_image, published, position FROM pages WHERE parent_id IS NULL ORDER BY favorited DESC, updated_at DESC", false)
        };

        let mut stmt = self.conn.prepare(query_str)?;

        let rows: Vec<Page> = if has_parent {
            let pid = parent_id.unwrap();
            stmt.query_map(params![pid], |row| self.row_to_page(row))?
                .collect::<Result<Vec<_>, _>>()?
        } else {
            stmt.query_map([], |row| self.row_to_page(row))?
                .collect::<Result<Vec<_>, _>>()?
        };

        Ok(rows)
    }

    pub fn get_children(&self, parent_id: &str) -> Result<Vec<Page>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, title, content, created_at, updated_at, parent_id, icon, page_type, favorited, tags, cover_image, published, position FROM pages WHERE parent_id = ?1 ORDER BY position, created_at",
        )?;
        let rows = stmt
            .query_map(params![parent_id], |row| self.row_to_page(row))?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    pub fn reorder_children(&self, parent_id: &str, child_ids: &[String]) -> Result<()> {
        for (i, child_id) in child_ids.iter().enumerate() {
            self.conn.execute(
                "UPDATE pages SET position = ?1 WHERE id = ?2 AND parent_id = ?3",
                params![i as i32, child_id, parent_id],
            )?;
        }
        Ok(())
    }

    pub fn set_cover_image(&self, id: &str, cover_image: Option<&str>) -> Result<()> {
        self.conn.execute(
            "UPDATE pages SET cover_image = ?1 WHERE id = ?2",
            params![cover_image, id],
        )?;
        Ok(())
    }

    pub fn set_published(&self, id: &str, published: bool) -> Result<bool> {
        self.conn.execute(
            "UPDATE pages SET published = ?1 WHERE id = ?2",
            params![published as i32, id],
        )?;
        Ok(published)
    }

    pub fn list_books(&self) -> Result<Vec<Page>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, title, content, created_at, updated_at, parent_id, icon, page_type, favorited, tags, cover_image, published, position FROM pages WHERE page_type = 'book' ORDER BY updated_at DESC",
        )?;
        let rows = stmt
            .query_map([], |row| self.row_to_page(row))?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    pub fn create_invite(&self, book_id: &str, email: &str, role: &str) -> Result<BookInvite> {
        let id = uuid::Uuid::new_v4().to_string();
        let token = uuid::Uuid::new_v4().to_string();
        let now = chrono::Utc::now().to_rfc3339();
        self.conn.execute(
            "INSERT INTO book_invites (id, book_id, email, role, token, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![id, book_id, email, role, token, now],
        )?;
        Ok(BookInvite { id, book_id: book_id.to_string(), email: email.to_string(), role: role.to_string(), token, created_at: now })
    }

    pub fn list_invites(&self, book_id: &str) -> Result<Vec<BookInvite>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, book_id, email, role, token, created_at FROM book_invites WHERE book_id = ?1 ORDER BY created_at",
        )?;
        let rows = stmt
            .query_map(params![book_id], |row| {
                Ok(BookInvite {
                    id: row.get(0)?,
                    book_id: row.get(1)?,
                    email: row.get(2)?,
                    role: row.get(3)?,
                    token: row.get(4)?,
                    created_at: row.get(5)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    pub fn revoke_invite(&self, invite_id: &str) -> Result<()> {
        self.conn.execute(
            "DELETE FROM book_invites WHERE id = ?1",
            params![invite_id],
        )?;
        Ok(())
    }

    pub fn delete_page(&self, id: &str) -> Result<()> {
        self.conn
            .execute("DELETE FROM page_blocks WHERE page_id = ?1", params![id])?;
        self.conn
            .execute("DELETE FROM database_rows WHERE database_id = ?1", params![id])?;
        self.conn
            .execute("DELETE FROM backlinks WHERE source_page_id = ?1 OR target_page_id = ?1", params![id])?;
        self.conn
            .execute("DELETE FROM book_invites WHERE book_id = ?1", params![id])?;
        self.conn
            .execute("DELETE FROM pages WHERE parent_id = ?1 OR id = ?1", params![id])?;
        Ok(())
    }

    pub fn search_pages(&self, query: &str) -> Result<Vec<Page>> {
        // Use FTS5 with BM25 ranking, fall back to LIKE if FTS fails
        let fts_query = query
            .split_whitespace()
            .filter(|w| !w.is_empty())
            .map(|w| format!("\"{}\"", w.replace('"', "")))
            .collect::<Vec<_>>()
            .join(" OR ");

        if fts_query.is_empty() {
            return Ok(Vec::new());
        }

        let sql = "SELECT p.id, p.title, p.content, p.created_at, p.updated_at, p.parent_id, p.icon, p.page_type, p.favorited, p.tags
                   FROM pages_fts f JOIN pages p ON p.rowid = f.rowid
                   WHERE pages_fts MATCH ?1
                   ORDER BY rank
                   LIMIT 50";

        let result: Result<Vec<Page>> = self
            .conn
            .prepare(sql)
            .map_err(|e| anyhow::anyhow!("FTS5 prepare: {e}"))
            .and_then(|mut stmt| {
                let rows = stmt
                    .query_map(params![&fts_query], |row| self.row_to_page(row))?
                    .collect::<Result<Vec<_>, _>>()?;
                Ok(rows)
            });

        match result {
            Ok(rows) => Ok(rows),
            Err(e) => {
                log::warn!("FTS5 search failed, falling back to LIKE: {e}");
                let pattern = format!("%{}%", query);
                let mut stmt = self.conn.prepare(
                    "SELECT id, title, content, created_at, updated_at, parent_id, icon, page_type, favorited, tags, cover_image, published, position FROM pages WHERE title LIKE ?1 OR content LIKE ?1 ORDER BY favorited DESC, updated_at DESC LIMIT 50",
                )?;
                let rows = stmt
                    .query_map(params![pattern], |row| self.row_to_page(row))?
                    .collect::<Result<Vec<_>, _>>()?;
                Ok(rows)
            }
        }
    }

    pub fn search_blocks(&self, query: &str, page_id: Option<&str>) -> Result<Vec<Block>> {
        let fts_query = query
            .split_whitespace()
            .filter(|w| !w.is_empty())
            .map(|w| format!("\"{}\"", w.replace('"', "")))
            .collect::<Vec<_>>()
            .join(" OR ");

        if fts_query.is_empty() {
            return Ok(Vec::new());
        }

        let sql = match page_id {
            Some(_) => "SELECT b.id, b.page_id, b.block_type, b.content, b.properties, b.position, b.parent_block_id, b.created_at, b.updated_at
                       FROM blocks_fts f JOIN page_blocks b ON b.rowid = f.rowid
                       WHERE blocks_fts MATCH ?1 AND b.page_id = ?2
                       ORDER BY rank
                       LIMIT 50",
            None => "SELECT b.id, b.page_id, b.block_type, b.content, b.properties, b.position, b.parent_block_id, b.created_at, b.updated_at
                    FROM blocks_fts f JOIN page_blocks b ON b.rowid = f.rowid
                    WHERE blocks_fts MATCH ?1
                    ORDER BY rank
                    LIMIT 50",
        };

        let prep = self.conn.prepare(sql);
        match prep {
            Ok(mut stmt) => {
                let rows = if let Some(pid) = page_id {
                    stmt.query_map(params![&fts_query, pid], |row| {
                        Ok(Block {
                            id: row.get(0)?,
                            page_id: row.get(1)?,
                            block_type: row.get(2)?,
                            content: row.get(3)?,
                            properties: row.get(4)?,
                            position: row.get(5)?,
                            parent_block_id: row.get(6)?,
                            created_at: row.get(7)?,
                            updated_at: row.get(8)?,
                        })
                    })?
                    .collect::<Result<Vec<_>, _>>()?
                } else {
                    stmt.query_map(params![&fts_query], |row| {
                        Ok(Block {
                            id: row.get(0)?,
                            page_id: row.get(1)?,
                            block_type: row.get(2)?,
                            content: row.get(3)?,
                            properties: row.get(4)?,
                            position: row.get(5)?,
                            parent_block_id: row.get(6)?,
                            created_at: row.get(7)?,
                            updated_at: row.get(8)?,
                        })
                    })?
                    .collect::<Result<Vec<_>, _>>()?
                };
                Ok(rows)
            }
            Err(e) => {
                log::warn!("FTS5 blocks search failed, falling back to LIKE: {e}");
                let pattern = format!("%{}%", query);
                let (sql, param): (String, Box<dyn rusqlite::types::ToSql>) =
                    if let Some(pid) = page_id {
                        (
                            "SELECT id, page_id, block_type, content, properties, position, parent_block_id, created_at, updated_at FROM page_blocks WHERE page_id = ?1 AND content LIKE ?2 ORDER BY position LIMIT 50".to_string(),
                            Box::new(pid.to_string()) as Box<dyn rusqlite::types::ToSql>,
                        )
                    } else {
                        (
                            "SELECT id, page_id, block_type, content, properties, position, parent_block_id, created_at, updated_at FROM page_blocks WHERE content LIKE ?1 ORDER BY position LIMIT 50".to_string(),
                            Box::new(String::new()) as Box<dyn rusqlite::types::ToSql>,
                        )
                    };
                let mut stmt = self.conn.prepare(&sql)?;
                let rows = if page_id.is_some() {
                    stmt.query_map(params![param, pattern], |row| {
                        Ok(Block {
                            id: row.get(0)?,
                            page_id: row.get(1)?,
                            block_type: row.get(2)?,
                            content: row.get(3)?,
                            properties: row.get(4)?,
                            position: row.get(5)?,
                            parent_block_id: row.get(6)?,
                            created_at: row.get(7)?,
                            updated_at: row.get(8)?,
                        })
                    })?
                    .collect::<Result<Vec<_>, _>>()?
                } else {
                    stmt.query_map(params![pattern], |row| {
                        Ok(Block {
                            id: row.get(0)?,
                            page_id: row.get(1)?,
                            block_type: row.get(2)?,
                            content: row.get(3)?,
                            properties: row.get(4)?,
                            position: row.get(5)?,
                            parent_block_id: row.get(6)?,
                            created_at: row.get(7)?,
                            updated_at: row.get(8)?,
                        })
                    })?
                    .collect::<Result<Vec<_>, _>>()?
                };
                Ok(rows)
            }
        }
    }

    // ── Favorites ──

    pub fn set_favorite(&self, id: &str, favorited: bool) -> Result<()> {
        let now = chrono::Utc::now().to_rfc3339();
        self.conn.execute(
            "UPDATE pages SET favorited = ?1, updated_at = ?2 WHERE id = ?3",
            params![favorited as i32, now, id],
        )?;
        Ok(())
    }

    pub fn toggle_favorite(&self, id: &str) -> Result<bool> {
        let now = chrono::Utc::now().to_rfc3339();
        self.conn.execute(
            "UPDATE pages SET favorited = CASE WHEN favorited THEN 0 ELSE 1 END, updated_at = ?1 WHERE id = ?2",
            params![now, id],
        )?;
        let new_state: bool = self
            .conn
            .query_row(
                "SELECT favorited FROM pages WHERE id = ?1",
                params![id],
                |row| row.get::<_, i32>(0),
            )
            .map(|v| v != 0)?;
        Ok(new_state)
    }

    pub fn list_favorites(&self) -> Result<Vec<Page>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, title, content, created_at, updated_at, parent_id, icon, page_type, favorited, tags, cover_image, published, position FROM pages WHERE favorited = 1 ORDER BY updated_at DESC",
        )?;

        let rows = stmt
            .query_map([], |row| self.row_to_page(row))?
            .collect::<Result<Vec<_>, _>>()?;

        Ok(rows)
    }

    // ── Tags ──

    pub fn add_tag(&self, id: &str, tag: &str) -> Result<()> {
        let page = self.get_page(id)?.context("Page not found")?;
        let mut tags = page.tags;
        let tag = tag.trim().to_lowercase();
        if !tags.contains(&tag) {
            tags.push(tag);
            let tags_str = tags.join(",");
            self.conn.execute(
                "UPDATE pages SET tags = ?1 WHERE id = ?2",
                params![tags_str, id],
            )?;
        }
        Ok(())
    }

    pub fn remove_tag(&self, id: &str, tag: &str) -> Result<()> {
        let page = self.get_page(id)?.context("Page not found")?;
        let mut tags = page.tags;
        let tag = tag.trim().to_lowercase();
        tags.retain(|t| t != &tag);
        let tags_str = tags.join(",");
        self.conn.execute(
            "UPDATE pages SET tags = ?1 WHERE id = ?2",
            params![tags_str, id],
        )?;
        Ok(())
    }

    pub fn get_page_tags(&self, id: &str) -> Result<Vec<String>> {
        let page = self.get_page(id)?.context("Page not found")?;
        Ok(page.tags)
    }

    pub fn list_all_tags(&self) -> Result<Vec<(String, usize)>> {
        let mut stmt = self
            .conn
            .prepare("SELECT tags FROM pages WHERE tags != ''")?;
        let rows = stmt.query_map([], |row| row.get::<_, String>(0))?;
        let mut tag_counts: std::collections::HashMap<String, usize> =
            std::collections::HashMap::new();
        for row in rows {
            let tags_str = row?;
            for tag in tags_str.split(',') {
                let tag = tag.trim().to_string();
                if !tag.is_empty() {
                    *tag_counts.entry(tag).or_insert(0) += 1;
                }
            }
        }
        let mut result: Vec<_> = tag_counts.into_iter().collect();
        result.sort_by(|a, b| b.1.cmp(&a.1));
        Ok(result)
    }

    // ── Blocks ──

    pub fn get_blocks(&self, page_id: &str) -> Result<Vec<Block>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, page_id, block_type, content, properties, position, parent_block_id, created_at, updated_at FROM page_blocks WHERE page_id = ?1 ORDER BY position",
        )?;

        let rows = stmt
            .query_map(params![page_id], |row| {
                Ok(Block {
                    id: row.get(0)?,
                    page_id: row.get(1)?,
                    block_type: row.get(2)?,
                    content: row.get(3)?,
                    properties: row.get(4)?,
                    position: row.get(5)?,
                    parent_block_id: row.get(6)?,
                    created_at: row.get(7)?,
                    updated_at: row.get(8)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        Ok(rows)
    }

    pub fn create_block(
        &self,
        page_id: &str,
        block_type: &str,
        content: &str,
        position: i32,
    ) -> Result<Block> {
        let id = uuid::Uuid::new_v4().to_string();
        let now = chrono::Utc::now().to_rfc3339();

        self.conn.execute(
            "INSERT INTO page_blocks (id, page_id, block_type, content, position, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6)",
            params![id, page_id, block_type, content, position, now],
        )?;

        Ok(Block {
            id,
            page_id: page_id.to_string(),
            block_type: block_type.to_string(),
            content: content.to_string(),
            properties: "{}".to_string(),
            position,
            parent_block_id: None,
            created_at: now.clone(),
            updated_at: now,
        })
    }

    pub fn get_block(&self, id: &str) -> Result<Block> {
        self.conn
            .query_row(
                "SELECT id, page_id, block_type, content, properties, position, parent_block_id, created_at, updated_at FROM page_blocks WHERE id = ?1",
                params![id],
                |row| {
                    Ok(Block {
                        id: row.get(0)?,
                        page_id: row.get(1)?,
                        block_type: row.get(2)?,
                        content: row.get(3)?,
                        properties: row.get(4)?,
                        position: row.get(5)?,
                        parent_block_id: row.get(6)?,
                        created_at: row.get(7)?,
                        updated_at: row.get(8)?,
                    })
                },
            )
            .context("Block not found")
    }

    pub fn update_block(&self, id: &str, content: &str, block_type: &str) -> Result<()> {
        let now = chrono::Utc::now().to_rfc3339();
        self.conn.execute(
            "UPDATE page_blocks SET content = ?1, block_type = ?2, updated_at = ?3 WHERE id = ?4",
            params![content, block_type, now, id],
        )?;
        Ok(())
    }

    pub fn delete_block(&self, id: &str) -> Result<()> {
        self.conn
            .execute("DELETE FROM page_blocks WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn reorder_blocks(&self, page_id: &str, block_ids: &[String]) -> Result<()> {
        for (i, block_id) in block_ids.iter().enumerate() {
            self.conn.execute(
                "UPDATE page_blocks SET position = ?1 WHERE id = ?2 AND page_id = ?3",
                params![i as i32, block_id, page_id],
            )?;
        }
        Ok(())
    }

    pub fn update_block_properties(&self, id: &str, properties: &str) -> Result<()> {
        let now = chrono::Utc::now().to_rfc3339();
        self.conn.execute(
            "UPDATE page_blocks SET properties = ?1, updated_at = ?2 WHERE id = ?3",
            params![properties, now, id],
        )?;
        Ok(())
    }

    // ── Database Rows ──

    pub fn get_rows(&self, database_id: &str) -> Result<Vec<DatabaseRow>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, database_id, properties, created_at, updated_at FROM database_rows WHERE database_id = ?1 ORDER BY created_at",
        )?;

        let rows = stmt
            .query_map(params![database_id], |row| {
                Ok(DatabaseRow {
                    id: row.get(0)?,
                    database_id: row.get(1)?,
                    properties: row.get(2)?,
                    created_at: row.get(3)?,
                    updated_at: row.get(4)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        Ok(rows)
    }

    pub fn create_row(&self, database_id: &str, properties: &str) -> Result<DatabaseRow> {
        let id = uuid::Uuid::new_v4().to_string();
        let now = chrono::Utc::now().to_rfc3339();

        self.conn.execute(
            "INSERT INTO database_rows (id, database_id, properties, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?4)",
            params![id, database_id, properties, now],
        )?;

        Ok(DatabaseRow {
            id,
            database_id: database_id.to_string(),
            properties: properties.to_string(),
            created_at: now.clone(),
            updated_at: now,
        })
    }

    pub fn get_row(&self, id: &str) -> Result<DatabaseRow> {
        self.conn
            .query_row(
                "SELECT id, database_id, properties, created_at, updated_at FROM database_rows WHERE id = ?1",
                params![id],
                |row| {
                    Ok(DatabaseRow {
                        id: row.get(0)?,
                        database_id: row.get(1)?,
                        properties: row.get(2)?,
                        created_at: row.get(3)?,
                        updated_at: row.get(4)?,
                    })
                },
            )
            .context("Row not found")
    }

    pub fn update_row(&self, id: &str, properties: &str) -> Result<()> {
        let now = chrono::Utc::now().to_rfc3339();
        self.conn.execute(
            "UPDATE database_rows SET properties = ?1, updated_at = ?2 WHERE id = ?3",
            params![properties, now, id],
        )?;
        Ok(())
    }

    pub fn delete_row(&self, id: &str) -> Result<()> {
        self.conn
            .execute("DELETE FROM database_rows WHERE id = ?1", params![id])?;
        Ok(())
    }

    // ── Database Schema ──

    pub fn get_database_schema(&self, page_id: &str) -> Result<Vec<DatabaseProperty>> {
        let schema_json: String = self.conn.query_row(
            "SELECT database_schema FROM pages WHERE id = ?1",
            params![page_id],
            |row| row.get(0),
        )?;
        let schema: Vec<DatabaseProperty> =
            serde_json::from_str(&schema_json).unwrap_or_default();
        Ok(schema)
    }

    pub fn set_database_schema(&self, page_id: &str, schema: &[DatabaseProperty]) -> Result<()> {
        let schema_json = serde_json::to_string(schema)?;
        let now = chrono::Utc::now().to_rfc3339();
        self.conn.execute(
            "UPDATE pages SET database_schema = ?1, updated_at = ?2 WHERE id = ?3",
            params![schema_json, now, page_id],
        )?;
        Ok(())
    }

    // ── Backlinks ──

    pub fn rebuild_backlinks(&self, page_id: &str) -> Result<()> {
        // Remove existing backlinks from this page
        self.conn.execute(
            "DELETE FROM backlinks WHERE source_page_id = ?1",
            params![page_id],
        )?;

        let page = self.get_page(page_id)?.context("Page not found")?;
        let content = page.content;

        // Find all [[wiki links]] in the content
        let mut all_pages = self.list_pages(None)?;
        let children = self.list_pages(Some(page_id))?;
        all_pages.extend(children);

        for link_text in find_wiki_links(&content) {
            // Try to find a page matching the link text (case-insensitive)
            if let Some(target) = all_pages.iter().find(|p| {
                p.title.to_lowercase() == link_text.to_lowercase()
                    || format!("{} {}", p.id, p.title).contains(&link_text)
            }) {
                // Find context (the line containing the link)
                let context = content
                    .lines()
                    .find(|line| line.contains(&format!("[[{}]]", link_text)))
                    .unwrap_or("")
                    .to_string();

                self.conn.execute(
                    "INSERT OR IGNORE INTO backlinks (source_page_id, target_page_id, context) VALUES (?1, ?2, ?3)",
                    params![page_id, target.id, context],
                )?;
            }
        }

        Ok(())
    }

    pub fn get_backlinks(&self, page_id: &str) -> Result<Vec<Backlink>> {
        let mut stmt = self.conn.prepare(
            "SELECT b.source_page_id, p.title, b.context FROM backlinks b JOIN pages p ON b.source_page_id = p.id WHERE b.target_page_id = ?1 ORDER BY p.title",
        )?;

        let rows = stmt
            .query_map(params![page_id], |row| {
                Ok(Backlink {
                    source_page_id: row.get(0)?,
                    source_page_title: row.get(1)?,
                    context: row.get(2)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        Ok(rows)
    }

    pub fn rebuild_all_backlinks(&self) -> Result<()> {
        self.conn
            .execute("DELETE FROM backlinks", [])?;
        let pages = self.list_pages(None)?;
        for page in &pages {
            self.rebuild_backlinks(&page.id)?;
        }
        Ok(())
    }

    // ── Export ──

    pub fn export_page_to_markdown(&self, id: &str) -> Result<String> {
        let page = self.get_page(id)?.context("Page not found")?;
        let mut md = String::new();

        md.push_str(&format!("# {}\n\n", page.title));

        let content = &page.content;
        if !content.is_empty() {
            md.push_str(content);
            md.push('\n');
        }

        let mut stmt = self.conn.prepare(
            "SELECT content, block_type FROM page_blocks WHERE page_id = ?1 ORDER BY position",
        )?;
        let rows = stmt
            .query_map(params![id], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })?;

        for row in rows {
            let (content, block_type) = row?;
            match block_type.as_str() {
                "heading1" => md.push_str(&format!("# {content}\n\n")),
                "heading2" => md.push_str(&format!("## {content}\n\n")),
                "heading3" => md.push_str(&format!("### {content}\n\n")),
                "bullet" => md.push_str(&format!("- {content}\n")),
                "numbered" => md.push_str(&format!("1. {content}\n")),
                "todo" => md.push_str(&format!("- [ ] {content}\n")),
                "todo_done" => md.push_str(&format!("- [x] {content}\n")),
                "code" => md.push_str(&format!("```\n{content}\n```\n\n")),
                "quote" => md.push_str(&format!("> {content}\n\n")),
                "divider" => md.push_str("---\n\n"),
                _ => md.push_str(&format!("{content}\n\n")),
            }
        }

        Ok(md)
    }

    pub fn import_from_markdown(&self, path: &Path, parent_id: Option<&str>) -> Result<Page> {
        let content = std::fs::read_to_string(path)?;
        let title = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Untitled")
            .to_string();

        let page = self.create_page(&title, &PageType::Document, parent_id)?;
        self.update_page_content(&page.id, &content)?;
        Ok(page)
    }

    pub fn sync_to_disk(&self, id: &str) -> Result<PathBuf> {
        let page = self.get_page(id)?.context("Page not found")?;
        let md = self.export_page_to_markdown(id)?;

        let pages_dir = self.data_dir.join("pages");
        std::fs::create_dir_all(&pages_dir)?;

        let safe_name = page.title.replace(['/', '\\', ':', '"', '*', '?', '<', '>', '|'], "_");
        let file_path = pages_dir.join(format!("{}.md", safe_name));
        std::fs::write(&file_path, md)?;

        Ok(file_path)
    }
}

// ── Page Templates ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Template {
    pub name: String,
    pub description: String,
    pub icon: String,
    pub blocks: Vec<TemplateBlock>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemplateBlock {
    pub block_type: String,
    pub content: String,
}

pub fn list_templates() -> Vec<Template> {
    vec![
        Template {
            name: "Meeting Notes".to_string(),
            description: "Agenda, action items, and decisions".to_string(),
            icon: "📋".to_string(),
            blocks: vec![
                TemplateBlock { block_type: "heading1".to_string(), content: "Meeting Notes".to_string() },
                TemplateBlock { block_type: "text".to_string(), content: "**Date:** ".to_string() },
                TemplateBlock { block_type: "text".to_string(), content: "**Attendees:** ".to_string() },
                TemplateBlock { block_type: "divider".to_string(), content: "".to_string() },
                TemplateBlock { block_type: "heading2".to_string(), content: "Agenda".to_string() },
                TemplateBlock { block_type: "bullet".to_string(), content: "Item 1".to_string() },
                TemplateBlock { block_type: "bullet".to_string(), content: "Item 2".to_string() },
                TemplateBlock { block_type: "heading2".to_string(), content: "Discussion".to_string() },
                TemplateBlock { block_type: "text".to_string(), content: "".to_string() },
                TemplateBlock { block_type: "heading2".to_string(), content: "Action Items".to_string() },
                TemplateBlock { block_type: "todo".to_string(), content: "Task 1 — @assignee".to_string() },
                TemplateBlock { block_type: "todo".to_string(), content: "Task 2 — @assignee".to_string() },
                TemplateBlock { block_type: "heading2".to_string(), content: "Next Steps".to_string() },
                TemplateBlock { block_type: "text".to_string(), content: "".to_string() },
            ],
        },
        Template {
            name: "Project Tracker".to_string(),
            description: "Goals, milestones, and status".to_string(),
            icon: "🎯".to_string(),
            blocks: vec![
                TemplateBlock { block_type: "heading1".to_string(), content: "Project: Untitled".to_string() },
                TemplateBlock { block_type: "callout".to_string(), content: "**Status:** 🟢 On Track".to_string() },
                TemplateBlock { block_type: "divider".to_string(), content: "".to_string() },
                TemplateBlock { block_type: "heading2".to_string(), content: "Goals".to_string() },
                TemplateBlock { block_type: "bullet".to_string(), content: "Goal 1".to_string() },
                TemplateBlock { block_type: "bullet".to_string(), content: "Goal 2".to_string() },
                TemplateBlock { block_type: "heading2".to_string(), content: "Milestones".to_string() },
                TemplateBlock { block_type: "todo".to_string(), content: "Milestone 1".to_string() },
                TemplateBlock { block_type: "todo".to_string(), content: "Milestone 2".to_string() },
                TemplateBlock { block_type: "heading2".to_string(), content: "Resources".to_string() },
                TemplateBlock { block_type: "bullet".to_string(), content: "".to_string() },
            ],
        },
        Template {
            name: "Daily Journal".to_string(),
            description: "Reflections, highlights, and gratitude".to_string(),
            icon: "📝".to_string(),
            blocks: vec![
                TemplateBlock { block_type: "heading1".to_string(), content: "Journal — ".to_string() },
                TemplateBlock { block_type: "divider".to_string(), content: "".to_string() },
                TemplateBlock { block_type: "heading2".to_string(), content: "🌟 Highlights".to_string() },
                TemplateBlock { block_type: "bullet".to_string(), content: "".to_string() },
                TemplateBlock { block_type: "heading2".to_string(), content: "💡 What I Learned".to_string() },
                TemplateBlock { block_type: "text".to_string(), content: "".to_string() },
                TemplateBlock { block_type: "heading2".to_string(), content: "🙏 Gratitude".to_string() },
                TemplateBlock { block_type: "bullet".to_string(), content: "".to_string() },
                TemplateBlock { block_type: "heading2".to_string(), content: "📅 Tomorrow".to_string() },
                TemplateBlock { block_type: "bullet".to_string(), content: "".to_string() },
            ],
        },
        Template {
            name: "Book Notes".to_string(),
            description: "Key ideas, quotes, and summaries".to_string(),
            icon: "📚".to_string(),
            blocks: vec![
                TemplateBlock { block_type: "heading1".to_string(), content: "Book: ".to_string() },
                TemplateBlock { block_type: "text".to_string(), content: "**Author:** ".to_string() },
                TemplateBlock { block_type: "divider".to_string(), content: "".to_string() },
                TemplateBlock { block_type: "heading2".to_string(), content: "Key Ideas".to_string() },
                TemplateBlock { block_type: "numbered".to_string(), content: "".to_string() },
                TemplateBlock { block_type: "numbered".to_string(), content: "".to_string() },
                TemplateBlock { block_type: "heading2".to_string(), content: "Quotes".to_string() },
                TemplateBlock { block_type: "quote".to_string(), content: "".to_string() },
                TemplateBlock { block_type: "heading2".to_string(), content: "Summary".to_string() },
                TemplateBlock { block_type: "text".to_string(), content: "".to_string() },
            ],
        },
    ]
}

impl Storage {
    pub fn create_page_from_template(&self, template_name: &str, title: &str) -> Result<Page> {
        let templates = list_templates();
        let template = templates.iter().find(|t| t.name == template_name)
            .context("Template not found")?;

        let page = self.create_page(title, &PageType::Document, None)?;

        for (i, tb) in template.blocks.iter().enumerate() {
            self.create_block(&page.id, &tb.block_type, &tb.content, i as i32)?;
        }

        Ok(page)
    }
}

fn find_wiki_links(content: &str) -> Vec<String> {
    let mut links = Vec::new();
    let mut remaining = content;
    while let Some(start) = remaining.find("[[") {
        remaining = &remaining[start + 2..];
        if let Some(end) = remaining.find("]]") {
            let link = remaining[..end].trim().to_string();
            if !link.is_empty() {
                links.push(link);
            }
            remaining = &remaining[end + 2..];
        } else {
            break;
        }
    }
    links
}

pub fn init_database(data_dir: &Path) -> Result<()> {
    let storage = Storage::open(data_dir)?;
    let root_pages = storage.list_pages(None)?;
    if root_pages.is_empty() {
        storage.create_page("Welcome", &PageType::Document, None)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn setup() -> (Storage, TempDir) {
        let dir = TempDir::new().unwrap();
        let storage = Storage::open(dir.path()).unwrap();
        (storage, dir)
    }

    #[test]
    fn test_create_and_get_page() {
        let (storage, _dir) = setup();
        let page = storage.create_page("Test", &PageType::Document, None).unwrap();
        let fetched = storage.get_page(&page.id).unwrap().unwrap();
        assert_eq!(fetched.title, "Test");
        assert_eq!(fetched.page_type, PageType::Document);
        assert!(!fetched.favorited);
        assert!(fetched.tags.is_empty());
    }

    #[test]
    fn test_update_content() {
        let (storage, _dir) = setup();
        let page = storage.create_page("Test", &PageType::Document, None).unwrap();
        storage.update_page_content(&page.id, "Hello, world!").unwrap();
        let fetched = storage.get_page(&page.id).unwrap().unwrap();
        assert_eq!(fetched.content, "Hello, world!");
    }

    #[test]
    fn test_nested_pages() {
        let (storage, _dir) = setup();
        let parent = storage.create_page("Parent", &PageType::Document, None).unwrap();
        let child = storage
            .create_page("Child", &PageType::Document, Some(&parent.id))
            .unwrap();
        let children = storage.list_pages(Some(&parent.id)).unwrap();
        assert_eq!(children.len(), 1);
        assert_eq!(children[0].id, child.id);
    }

    #[test]
    fn test_search_pages() {
        let (storage, _dir) = setup();
        let page = storage
            .create_page("My Document", &PageType::Document, None)
            .unwrap();
        storage
            .update_page_content(&page.id, "This is about Rust programming")
            .unwrap();
        let results = storage.search_pages("Rust").unwrap();
        assert_eq!(results.len(), 1);
    }

    #[test]
    fn test_export_markdown() {
        let (storage, _dir) = setup();
        let page = storage
            .create_page("Test Page", &PageType::Document, None)
            .unwrap();
        let md = storage.export_page_to_markdown(&page.id).unwrap();
        assert!(md.starts_with("# Test Page"));
    }

    #[test]
    fn test_delete_page() {
        let (storage, _dir) = setup();
        let page = storage.create_page("Delete Me", &PageType::Document, None).unwrap();
        storage.delete_page(&page.id).unwrap();
        assert!(storage.get_page(&page.id).unwrap().is_none());
    }

    #[test]
    fn test_favorites() {
        let (storage, _dir) = setup();
        let page = storage.create_page("Fav", &PageType::Document, None).unwrap();
        let state = storage.toggle_favorite(&page.id).unwrap();
        assert!(state);
        let fetched = storage.get_page(&page.id).unwrap().unwrap();
        assert!(fetched.favorited);
        let favs = storage.list_favorites().unwrap();
        assert_eq!(favs.len(), 1);
        storage.set_favorite(&page.id, false).unwrap();
        let fetched = storage.get_page(&page.id).unwrap().unwrap();
        assert!(!fetched.favorited);
    }

    #[test]
    fn test_tags() {
        let (storage, _dir) = setup();
        let page = storage.create_page("Tagged", &PageType::Document, None).unwrap();
        storage.add_tag(&page.id, "rust").unwrap();
        storage.add_tag(&page.id, "web").unwrap();
        let tags = storage.get_page_tags(&page.id).unwrap();
        assert_eq!(tags.len(), 2);
        assert!(tags.contains(&"rust".to_string()));
        storage.remove_tag(&page.id, "rust").unwrap();
        let tags = storage.get_page_tags(&page.id).unwrap();
        assert_eq!(tags.len(), 1);
    }

    #[test]
    fn test_blocks() {
        let (storage, _dir) = setup();
        let page = storage.create_page("Blocks", &PageType::Document, None).unwrap();
        let b1 = storage
            .create_block(&page.id, "heading1", "Title", 0)
            .unwrap();
        let b2 = storage
            .create_block(&page.id, "text", "Hello world", 1)
            .unwrap();
        let blocks = storage.get_blocks(&page.id).unwrap();
        assert_eq!(blocks.len(), 2);
        storage.update_block(&b1.id, "New Title", "heading1").unwrap();
        let updated = storage.get_block(&b1.id).unwrap();
        assert_eq!(updated.content, "New Title");
        storage.reorder_blocks(&page.id, &[b2.id.clone(), b1.id.clone()]).unwrap();
        let reordered = storage.get_blocks(&page.id).unwrap();
        assert_eq!(reordered[0].id, b2.id);
        storage.delete_block(&b1.id).unwrap();
        let blocks = storage.get_blocks(&page.id).unwrap();
        assert_eq!(blocks.len(), 1);
    }

    #[test]
    fn test_database_rows() {
        let (storage, _dir) = setup();
        let db = storage.create_page("DB", &PageType::Database, None).unwrap();
        let row = storage.create_row(&db.id, r#"{"name": "Item 1", "status": "Done"}"#).unwrap();
        let rows = storage.get_rows(&db.id).unwrap();
        assert_eq!(rows.len(), 1);
        assert!(rows[0].properties.contains("Item 1"));
        storage.update_row(&row.id, r#"{"name": "Item 1 updated", "status": "In Progress"}"#).unwrap();
        let updated = storage.get_row(&row.id).unwrap();
        assert!(updated.properties.contains("In Progress"));
        storage.delete_row(&row.id).unwrap();
        assert!(storage.get_rows(&db.id).unwrap().is_empty());
    }

    #[test]
    fn test_backlinks() {
        let (storage, _dir) = setup();
        let target = storage.create_page("Target Page", &PageType::Document, None).unwrap();
        let source = storage.create_page("Source", &PageType::Document, None).unwrap();
        storage
            .update_page_content(&source.id, &format!("Check out [[Target Page]] for details"))
            .unwrap();
        let backlinks = storage.get_backlinks(&target.id).unwrap();
        assert_eq!(backlinks.len(), 1);
        assert_eq!(backlinks[0].source_page_id, source.id);
        assert!(backlinks[0].context.contains("Target Page"));
    }

    #[test]
    fn test_search_blocks_fts() {
        let (storage, _dir) = setup();
        let page = storage.create_page("Page", &PageType::Document, None).unwrap();
        storage.create_block(&page.id, "text", "Rust memory safety", 0).unwrap();
        storage.create_block(&page.id, "text", "Swift optionals", 1).unwrap();
        let results = storage.search_blocks("memory", None).unwrap();
        assert_eq!(results.len(), 1);
        assert!(results[0].content.contains("memory"));
    }

    #[test]
    fn test_search_blocks_within_page() {
        let (storage, _dir) = setup();
        let p1 = storage.create_page("P1", &PageType::Document, None).unwrap();
        let p2 = storage.create_page("P2", &PageType::Document, None).unwrap();
        storage.create_block(&p1.id, "text", "unique content alpha", 0).unwrap();
        storage.create_block(&p2.id, "text", "unique content beta", 0).unwrap();
        let results = storage.search_blocks("unique", Some(&p1.id)).unwrap();
        assert_eq!(results.len(), 1);
        assert!(results[0].content.contains("alpha"));
    }

    #[test]
    fn test_search_empty_query() {
        let (storage, _dir) = setup();
        let page = storage.create_page("Page", &PageType::Document, None).unwrap();
        storage.update_page_content(&page.id, "hello world").unwrap();
        let results = storage.search_pages("").unwrap();
        assert!(results.is_empty());
    }

    #[test]
    fn test_search_special_chars() {
        let (storage, _dir) = setup();
        let page = storage.create_page("Test", &PageType::Document, None).unwrap();
        storage.update_page_content(&page.id, "C++ is great").unwrap();
        let results = storage.search_pages("C++").unwrap();
        assert_eq!(results.len(), 1);
    }

    #[test]
    fn test_page_not_found() {
        let (storage, _dir) = setup();
        let result = storage.get_page("nonexistent-id").unwrap();
        assert!(result.is_none());
    }

    #[test]
    fn test_duplicate_tags() {
        let (storage, _dir) = setup();
        let page = storage.create_page("Page", &PageType::Document, None).unwrap();
        storage.add_tag(&page.id, "rust").unwrap();
        storage.add_tag(&page.id, "rust").unwrap();
        let tags = storage.get_page_tags(&page.id).unwrap();
        assert_eq!(tags.len(), 1);
    }

    #[test]
    fn test_block_html_content() {
        let (storage, _dir) = setup();
        let page = storage.create_page("Page", &PageType::Document, None).unwrap();
        let block = storage.create_block(&page.id, "text", "<b>Bold</b> and <i>italic</i>", 0).unwrap();
        assert!(block.content.contains("<b>Bold</b>"));
        assert!(block.content.contains("<i>italic</i>"));
    }

    #[test]
    fn test_empty_content_blocks() {
        let (storage, _dir) = setup();
        let page = storage.create_page("Page", &PageType::Document, None).unwrap();
        let b = storage.create_block(&page.id, "divider", "", 0).unwrap();
        assert!(b.content.is_empty());
    }

    #[test]
    fn test_database_schema() {
        let (storage, _dir) = setup();
        let db = storage.create_page("DB Schema", &PageType::Database, None).unwrap();
        let schema = vec![
            DatabaseProperty {
                name: "Name".to_string(),
                property_type: "text".to_string(),
                options: vec![],
            },
            DatabaseProperty {
                name: "Status".to_string(),
                property_type: "select".to_string(),
                options: vec!["Todo".to_string(), "In Progress".to_string(), "Done".to_string()],
            },
        ];
        storage.set_database_schema(&db.id, &schema).unwrap();
        let fetched = storage.get_database_schema(&db.id).unwrap();
        assert_eq!(fetched.len(), 2);
        assert_eq!(fetched[0].name, "Name");
        assert_eq!(fetched[1].options.len(), 3);
    }
}
