use crate::storage::{Block, BookInvite, DatabaseProperty, DatabaseRow, Page, PageType, Storage};
use crate::LoomConfig;
use anyhow::Result;
use serde::Serialize;
use std::sync::Mutex;
use tokio::sync::broadcast;

#[derive(Clone, Debug, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum WsEvent {
    PageCreated { page: Page },
    PageUpdated { page: Page },
    PageDeleted { page_id: String },
    BlockCreated { block: Block, page_id: String },
    BlockUpdated { block: Block, page_id: String },
    BlockDeleted { block_id: String, page_id: String },
    BlocksReordered { page_id: String, block_ids: Vec<String> },
    RowCreated { row: DatabaseRow, db_id: String },
    RowUpdated { row: DatabaseRow, db_id: String },
    RowDeleted { row_id: String, db_id: String },
    SchemaUpdated { db_id: String, schema: Vec<DatabaseProperty> },
    FavoriteToggled { page_id: String, favorited: bool },
    TagAdded { page_id: String, tag: String },
    TagRemoved { page_id: String, tag: String },
}

pub struct AppState {
    pub store: Mutex<Storage>,
    pub data_dir: String,
    pub ws_tx: broadcast::Sender<WsEvent>,
}

impl AppState {
    pub fn new(config: &LoomConfig) -> Result<Self> {
        let store = Storage::open(&config.data_dir)?;
        let data_dir = config.data_dir.to_string_lossy().to_string();
        let (ws_tx, _) = broadcast::channel(256);
        Ok(Self {
            store: Mutex::new(store),
            data_dir,
            ws_tx,
        })
    }

    // ── Pages ──

    pub fn list_pages(&self, parent_id: Option<&str>) -> Result<Vec<Page>> {
        self.store.lock().unwrap().list_pages(parent_id)
    }

    pub fn get_page(&self, id: &str) -> Result<Option<Page>> {
        self.store.lock().unwrap().get_page(id)
    }

    pub fn create_page(&self, title: &str, page_type: &str, parent_id: Option<&str>) -> Result<Page> {
        let pt = match page_type {
            "database" => PageType::Database,
            "canvas" => PageType::Canvas,
            "book" => PageType::Book,
            _ => PageType::Document,
        };
        self.store.lock().unwrap().create_page(title, &pt, parent_id)
    }

    pub fn update_content(&self, id: &str, content: &str) -> Result<()> {
        self.store.lock().unwrap().update_page_content(id, content)
    }

    pub fn update_title(&self, id: &str, title: &str) -> Result<()> {
        self.store.lock().unwrap().update_page_title(id, title)
    }

    pub fn update_icon(&self, id: &str, icon: Option<&str>) -> Result<()> {
        self.store.lock().unwrap().update_page_icon(id, icon)
    }

    pub fn delete_page(&self, id: &str) -> Result<()> {
        self.store.lock().unwrap().delete_page(id)
    }

    pub fn search_pages(&self, query: &str) -> Result<Vec<Page>> {
        self.store.lock().unwrap().search_pages(query)
    }

    pub fn search_blocks(&self, query: &str, page_id: Option<&str>) -> Result<Vec<Block>> {
        self.store.lock().unwrap().search_blocks(query, page_id)
    }

    pub fn export_markdown(&self, id: &str) -> Result<String> {
        self.store.lock().unwrap().export_page_to_markdown(id)
    }

    // ── Favorites ──

    pub fn toggle_favorite(&self, id: &str) -> Result<bool> {
        self.store.lock().unwrap().toggle_favorite(id)
    }

    pub fn set_favorite(&self, id: &str, favorited: bool) -> Result<()> {
        self.store.lock().unwrap().set_favorite(id, favorited)
    }

    pub fn list_favorites(&self) -> Result<Vec<Page>> {
        self.store.lock().unwrap().list_favorites()
    }

    // ── Tags ──

    pub fn get_page_tags(&self, id: &str) -> Result<Vec<String>> {
        self.store.lock().unwrap().get_page_tags(id)
    }

    pub fn add_tag(&self, id: &str, tag: &str) -> Result<()> {
        self.store.lock().unwrap().add_tag(id, tag)
    }

    pub fn remove_tag(&self, id: &str, tag: &str) -> Result<()> {
        self.store.lock().unwrap().remove_tag(id, tag)
    }

    pub fn list_all_tags(&self) -> Result<Vec<(String, usize)>> {
        self.store.lock().unwrap().list_all_tags()
    }

    // ── Blocks ──

    pub fn get_blocks(&self, page_id: &str) -> Result<Vec<Block>> {
        self.store.lock().unwrap().get_blocks(page_id)
    }

    pub fn create_block(&self, page_id: &str, block_type: &str, content: &str, position: i32) -> Result<Block> {
        self.store.lock().unwrap().create_block(page_id, block_type, content, position)
    }

    pub fn update_block(&self, id: &str, content: &str, block_type: &str) -> Result<()> {
        self.store.lock().unwrap().update_block(id, content, block_type)
    }

    pub fn delete_block(&self, id: &str) -> Result<()> {
        self.store.lock().unwrap().delete_block(id)
    }

    pub fn reorder_blocks(&self, page_id: &str, block_ids: &[String]) -> Result<()> {
        self.store.lock().unwrap().reorder_blocks(page_id, block_ids)
    }

    // ── Database Rows ──

    pub fn get_rows(&self, database_id: &str) -> Result<Vec<DatabaseRow>> {
        self.store.lock().unwrap().get_rows(database_id)
    }

    pub fn create_row(&self, database_id: &str, properties: &str) -> Result<DatabaseRow> {
        self.store.lock().unwrap().create_row(database_id, properties)
    }

    pub fn update_row(&self, id: &str, properties: &str) -> Result<()> {
        self.store.lock().unwrap().update_row(id, properties)
    }

    pub fn delete_row(&self, id: &str) -> Result<()> {
        self.store.lock().unwrap().delete_row(id)
    }

    // ── Database Schema ──

    pub fn get_database_schema(&self, page_id: &str) -> Result<Vec<DatabaseProperty>> {
        self.store.lock().unwrap().get_database_schema(page_id)
    }

    pub fn set_database_schema(&self, page_id: &str, schema: &[DatabaseProperty]) -> Result<()> {
        self.store.lock().unwrap().set_database_schema(page_id, schema)
    }

    // ── Backlinks ──

    pub fn get_backlinks(&self, page_id: &str) -> Result<Vec<crate::storage::Backlink>> {
        self.store.lock().unwrap().get_backlinks(page_id)
    }

    // ── Book Features ──

    pub fn list_books(&self) -> Result<Vec<Page>> {
        self.store.lock().unwrap().list_books()
    }

    pub fn get_children(&self, parent_id: &str) -> Result<Vec<Page>> {
        self.store.lock().unwrap().get_children(parent_id)
    }

    pub fn reorder_children(&self, parent_id: &str, child_ids: &[String]) -> Result<()> {
        self.store.lock().unwrap().reorder_children(parent_id, child_ids)
    }

    pub fn set_cover_image(&self, id: &str, cover_image: Option<&str>) -> Result<()> {
        self.store.lock().unwrap().set_cover_image(id, cover_image)
    }

    pub fn set_published(&self, id: &str, published: bool) -> Result<bool> {
        self.store.lock().unwrap().set_published(id, published)
    }

    pub fn create_invite(&self, book_id: &str, email: &str, role: &str) -> Result<BookInvite> {
        self.store.lock().unwrap().create_invite(book_id, email, role)
    }

    pub fn list_invites(&self, book_id: &str) -> Result<Vec<BookInvite>> {
        self.store.lock().unwrap().list_invites(book_id)
    }

    pub fn revoke_invite(&self, invite_id: &str) -> Result<()> {
        self.store.lock().unwrap().revoke_invite(invite_id)
    }
}
