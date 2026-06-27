use crate::tui::app::App;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, Paragraph, Wrap};
use ratatui::Frame;

pub fn draw(frame: &mut Frame, app: &App) {
    let main_layout = Layout::default()
        .direction(Direction::Horizontal)
        .constraints(vec![Constraint::Percentage(25), Constraint::Percentage(75)])
        .split(frame.area());

    draw_sidebar(frame, main_layout[0], app);
    draw_editor(frame, main_layout[1], app);

    if app.show_command {
        draw_command_bar(frame, frame.area(), app);
    }
}

fn draw_sidebar(frame: &mut Frame, area: Rect, app: &App) {
    let block = Block::default()
        .title(" Pages ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));

    let items: Vec<ListItem> = app
        .pages
        .iter()
        .enumerate()
        .map(|(i, page)| {
            let icon = match page.page_type {
                PageType::Document => "📄",
                PageType::Database => "🗄️",
                PageType::Canvas => "🎨",
                PageType::Book => "📖",
            };
            let style = if i == app.selected_idx {
                Style::default()
                    .bg(Color::Blue)
                    .fg(Color::White)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };
            let title = if page.title.is_empty() {
                "Untitled"
            } else {
                &page.title
            };
            ListItem::new(format!("{icon} {title}")).style(style)
        })
        .collect();

    let list = List::new(items).block(block).highlight_style(
        Style::default()
            .bg(Color::Blue)
            .fg(Color::White)
            .add_modifier(Modifier::BOLD),
    );

    frame.render_widget(list, area);
}

fn draw_editor(frame: &mut Frame, area: Rect, app: &App) {
    let title = app
        .current_page
        .as_ref()
        .map(|p| {
            if p.title.is_empty() {
                "Untitled"
            } else {
                p.title.as_str()
            }
        })
        .unwrap_or("No page selected");

    let block = Block::default()
        .title(format!(" {title} "))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Yellow));

    let content = if app.editor_content.is_empty() {
        "Select a page from the sidebar or press 'n' to create a new one.\n\nShortcuts:\n  n  — New page\n  /  — Search\n  :  — Command\n  s  — Save\n  q  — Quit"
    } else {
        &app.editor_content
    };

    let lines: Vec<Line> = content
        .lines()
        .skip(app.scroll_offset)
        .take((area.height as usize).saturating_sub(3))
        .map(|line| {
            if line.starts_with('#') {
                Line::from(Span::styled(
                    line,
                    Style::default()
                        .fg(Color::Cyan)
                        .add_modifier(Modifier::BOLD),
                ))
            } else if line.starts_with("- [x]") {
                Line::from(Span::styled(
                    line,
                    Style::default()
                        .fg(Color::Green)
                        .add_modifier(Modifier::DIM),
                ))
            } else if line.starts_with("- [ ]") {
                Line::from(Span::styled(line, Style::default().fg(Color::Yellow)))
            } else if line.starts_with("> ") {
                Line::from(Span::styled(line, Style::default().fg(Color::Magenta)))
            } else if line.starts_with("```") {
                Line::from(Span::styled(
                    line,
                    Style::default()
                        .fg(Color::Red)
                        .add_modifier(Modifier::DIM),
                ))
            } else {
                Line::from(Span::raw(line))
            }
        })
        .collect();

    let paragraph = Paragraph::new(lines)
        .block(block)
        .wrap(Wrap { trim: false });

    frame.render_widget(paragraph, area);

    // Status bar
    let status_area = Layout::default()
        .direction(Direction::Vertical)
        .constraints(vec![
            Constraint::Min(1),
            Constraint::Length(1), // Reserve for status at the bottom
        ])
        .split(frame.area());

    if !app.status_message.is_empty() {
        let status = Paragraph::new(Span::styled(
            &app.status_message,
            Style::default().fg(Color::Green),
        ))
        .style(Style::default().bg(Color::DarkGray));
        frame.render_widget(status, status_area[1]);
    }

    if app.show_search {
        let search_area = Rect::new(area.x + 2, area.y + 1, area.width.saturating_sub(4), 3);
        let search_block = Block::default()
            .title(" Search ")
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Cyan));
        let search_input =
            Paragraph::new(app.search_query.as_str()).block(search_block);
        frame.render_widget(search_input, search_area);
    }
}

fn draw_command_bar(frame: &mut Frame, _area: Rect, app: &App) {
    let area = Rect::new(0, 0, 60, 3);
    let block = Block::default()
        .title(" Command ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Yellow));
    let input = Paragraph::new(app.command_input.as_str())
        .block(block)
        .wrap(Wrap { trim: false });
    frame.render_widget(input, area);
}

use crate::storage::PageType;
