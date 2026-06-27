use crate::storage::{Page, PageType, Storage};
use crate::tui::handler;
use anyhow::Result;
use crossterm::event::{DisableMouseCapture, EnableMouseCapture};
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;
use std::io::stdout;
pub struct App {
    pub store: Storage,
    pub pages: Vec<Page>,
    pub selected_idx: usize,
    pub editor_content: String,
    pub current_page: Option<Page>,
    pub search_query: String,
    pub show_search: bool,
    pub show_command: bool,
    pub command_input: String,
    pub status_message: String,
    pub needs_redraw: bool,
    pub scroll_offset: usize,
}

impl App {
    pub fn new(store: Storage) -> Self {
        let pages = store.list_pages(None).unwrap_or_default();
        Self {
            store,
            pages,
            selected_idx: 0,
            editor_content: String::new(),
            current_page: None,
            search_query: String::new(),
            show_search: false,
            show_command: false,
            command_input: String::new(),
            status_message: String::new(),
            needs_redraw: true,
            scroll_offset: 0,
        }
    }

    pub async fn run(&mut self) -> Result<()> {
        enable_raw_mode()?;
        let mut stderr = stdout();
        crossterm::execute!(stderr, EnterAlternateScreen, EnableMouseCapture)?;
        let backend = CrosstermBackend::new(stderr);
        let mut terminal = Terminal::new(backend)?;
        terminal.clear()?;

        if !self.pages.is_empty() {
            self.load_page(self.selected_idx);
        }

        let res = handler::run_event_loop(&mut terminal, self).await;

        let mut stderr = stdout();
        crossterm::execute!(stderr, LeaveAlternateScreen, DisableMouseCapture)?;
        disable_raw_mode()?;
        terminal.show_cursor()?;

        res
    }

    pub fn load_page(&mut self, idx: usize) {
        if idx < self.pages.len() {
            let page = &self.pages[idx];
            if let Ok(Some(full)) = self.store.get_page(&page.id) {
                self.current_page = Some(full.clone());
                self.editor_content = full.content;
                self.selected_idx = idx;
                self.status_message = format!("Page: {}", full.title);
            }
        }
    }

    pub fn save_page(&mut self) -> Result<()> {
        if let Some(ref page) = self.current_page {
            self.store
                .update_page_content(&page.id, &self.editor_content)?;
            self.status_message = "Saved".to_string();
            self.refresh_pages()?;
        }
        Ok(())
    }

    pub fn create_page(&mut self, title: &str) -> Result<()> {
        let page = self.store.create_page(title, &PageType::Document, None)?;
        self.pages.push(page.clone());
        let idx = self.pages.len() - 1;
        self.load_page(idx);
        self.status_message = format!("Created: {title}");
        Ok(())
    }

    pub fn delete_current_page(&mut self) -> Result<()> {
        if let Some(ref page) = self.current_page {
            self.store.delete_page(&page.id)?;
            self.status_message = format!("Deleted: {}", page.title);
            self.current_page = None;
            self.editor_content.clear();
            self.refresh_pages()?;
        }
        Ok(())
    }

    pub fn search_pages(&mut self, query: &str) -> Result<()> {
        self.pages = self.store.search_pages(query)?;
        self.selected_idx = 0;
        if !self.pages.is_empty() {
            self.load_page(0);
        }
        Ok(())
    }

    pub fn refresh_pages(&mut self) -> Result<()> {
        self.pages = self.store.list_pages(None)?;
        if self.pages.is_empty() {
            self.current_page = None;
            self.editor_content.clear();
        } else if self.selected_idx >= self.pages.len() {
            self.selected_idx = self.pages.len() - 1;
            self.load_page(self.selected_idx);
        }
        Ok(())
    }

    pub fn scroll_up(&mut self) {
        self.scroll_offset = self.scroll_offset.saturating_sub(3);
    }

    pub fn scroll_down(&mut self) {
        let max = self.editor_content.lines().count().saturating_sub(10);
        self.scroll_offset = self.scroll_offset.saturating_add(3).min(max);
    }

    pub fn rename_page(&mut self, new_title: &str) -> Result<()> {
        if let Some(ref page) = self.current_page {
            self.store.update_page_title(&page.id, new_title)?;
            self.status_message = format!("Renamed to: {new_title}");
            self.refresh_pages()?;
        }
        Ok(())
    }
}
