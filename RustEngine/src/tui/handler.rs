use crate::tui::app::App;
use anyhow::Result;
use crossterm::event::{Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;
use std::io::Stdout;
use std::time::Duration;

pub async fn run_event_loop(
    terminal: &mut Terminal<CrosstermBackend<Stdout>>,
    app: &mut App,
) -> Result<()> {
    loop {
        terminal.draw(|f| super::ui::draw(f, app))?;

        if crossterm::event::poll(Duration::from_millis(100))? {
            let event = crossterm::event::read()?;
            if let Event::Key(key) = event {
                if key.kind == KeyEventKind::Press {
                    if app.show_command {
                        handle_command_mode(app, key)?;
                    } else if app.show_search {
                        handle_search_mode(app, key)?;
                    } else {
                        if !handle_normal_mode(app, key)? {
                            break;
                        }
                    }
                }
            }
        }
    }
    Ok(())
}

fn handle_normal_mode(app: &mut App, key: crossterm::event::KeyEvent) -> Result<bool> {
    match key.code {
        KeyCode::Char('q') => return Ok(false),
        KeyCode::Char('n') => {
            let title = format!("New Page {}", app.pages.len() + 1);
            app.create_page(&title)?;
        }
        KeyCode::Char('s') => {
            app.save_page()?;
        }
        KeyCode::Char('/') => {
            app.show_search = true;
            app.search_query.clear();
        }
        KeyCode::Char(':') => {
            app.show_command = true;
            app.command_input.clear();
        }
        KeyCode::Char('j') | KeyCode::Down => {
            if app.selected_idx + 1 < app.pages.len() {
                app.load_page(app.selected_idx + 1);
            }
        }
        KeyCode::Char('k') | KeyCode::Up => {
            if app.selected_idx > 0 {
                app.load_page(app.selected_idx - 1);
            }
        }
        KeyCode::Char('d') => {
            if key.modifiers == KeyModifiers::CONTROL {
                app.scroll_down();
            }
        }
        KeyCode::Char('u') => {
            if key.modifiers == KeyModifiers::CONTROL {
                app.scroll_up();
            }
        }
        KeyCode::Char('G') => {
            app.scroll_offset = app.editor_content.lines().count().saturating_sub(10);
        }
        KeyCode::Char('g') => {
            app.scroll_offset = 0;
        }
        KeyCode::Char('D') => {
            app.delete_current_page()?;
        }
        KeyCode::Esc => {
            app.show_search = false;
            app.show_command = false;
        }
        _ => {}
    }
    Ok(true)
}

fn handle_search_mode(app: &mut App, key: crossterm::event::KeyEvent) -> Result<()> {
    match key.code {
        KeyCode::Esc => {
            app.show_search = false;
            app.refresh_pages()?;
        }
        KeyCode::Enter => {
            app.show_search = false;
            let q = app.search_query.clone();
            app.search_pages(&q)?;
            if !app.pages.is_empty() {
                app.load_page(0);
            }
        }
        KeyCode::Backspace => {
            app.search_query.pop();
        }
        KeyCode::Char(c) => {
            app.search_query.push(c);
            if !app.search_query.is_empty() {
                let q = app.search_query.clone();
                app.search_pages(&q)?;
                if app.pages.is_empty() {
                    app.current_page = None;
                    app.editor_content.clear();
                }
            } else {
                app.refresh_pages()?;
            }
        }
        _ => {}
    }
    Ok(())
}

fn handle_command_mode(app: &mut App, key: crossterm::event::KeyEvent) -> Result<()> {
    match key.code {
        KeyCode::Esc => {
            app.show_command = false;
        }
        KeyCode::Enter => {
            let cmd = app.command_input.trim().to_string();
            app.show_command = false;
            execute_command(app, &cmd)?;
        }
        KeyCode::Backspace => {
            app.command_input.pop();
        }
        KeyCode::Char(c) => {
            app.command_input.push(c);
        }
        _ => {}
    }
    Ok(())
}

fn execute_command(app: &mut App, cmd: &str) -> Result<()> {
    let parts: Vec<&str> = cmd.splitn(2, ' ').collect();
    match parts[0] {
        "rename" | "rn" => {
            if parts.len() > 1 {
                app.rename_page(parts[1])?;
            }
        }
        "new" | "create" => {
            let title = parts.get(1).unwrap_or(&"Untitled");
            app.create_page(title)?;
        }
        "delete" | "rm" => {
            app.delete_current_page()?;
        }
        "save" | "w" => {
            app.save_page()?;
        }
        "help" | "h" => {
            app.status_message = "Commands: rename <t>, new <t>, delete, save, help".to_string();
        }
        _ => {
            app.status_message = format!("Unknown command: {}", cmd);
        }
    }
    Ok(())
}
