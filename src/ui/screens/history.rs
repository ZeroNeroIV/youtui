use crate::ui::app::{App, ListFocus};
use crate::ui::components;
use crossterm::event::KeyCode;
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Style},
    widgets::{Block, Borders, Padding, Paragraph},
    Frame,
};

pub fn render(f: &mut Frame, area: Rect, app: &App) {
    let filtered = app.filter_by_query(&app.history_results);
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(5),
            Constraint::Min(0),
            Constraint::Length(3),
        ])
        .split(area);

    components::render_header(
        f,
        chunks[0],
        "History",
        &format!("• {} items", filtered.len()),
        &app.theme,
    );

    let display_text = if app.search_query.is_empty() {
        "Filter history...".to_string()
    } else {
        format!("{}▌", app.search_query)
    };
    let input = Paragraph::new(display_text)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Red))
                .padding(Padding::uniform(1)),
        )
        .style(Style::default().fg(Color::Yellow).bg(Color::Blue));
    f.render_widget(input, chunks[1]);

    if filtered.is_empty() {
        components::render_empty_state(
            f,
            chunks[2],
            &app.theme,
            "History",
            components::ErrorCategory::EmptyHistory.message(),
            Some("🕒"),
        );
    } else {
        let item_height = 6 + components::DesignTokens::ITEM_GAP;
        let offset = app.history_state.selected().unwrap_or(0);
        let visible_count = (chunks[2].height / item_height) as usize;

        for (i, entry) in filtered.iter().enumerate().skip(offset).take(visible_count) {
            let rect = Rect::new(
                chunks[2].x,
                chunks[2].y + (i - offset) as u16 * item_height,
                chunks[2].width,
                6,
            );
            let channel = entry.channel.as_deref().unwrap_or("Unknown");
            let meta = format!("{} • Watched {}", channel, entry.watched_at);
            let is_selected = app.history_state.selected() == Some(i);
            let is_focused = app.history_focus == ListFocus::List;

            components::render_item_card(
                f,
                rect,
                &entry.title,
                &meta,
                &app.theme,
                is_selected,
                is_focused,
            );
        }
    }

    components::render_info_bar(
        f,
        chunks[3],
        &[("Theme", &app.theme.name), ("Filter", &app.search_query)],
        &app.theme,
    );
}

pub fn handle_event(app: &mut App, key: KeyCode) {
    match key {
        KeyCode::Char('c') => {
            if let Err(e) = app.db.clear_history() {
                app.set_error(format!("Failed to clear history: {}", e));
            } else {
                app.history_results.clear();
                app.history_state = ratatui::widgets::ListState::default();
            }
        }
        KeyCode::Char('d') => app.handle_download_shortcut(),
        KeyCode::Tab => {
            app.history_focus = match app.history_focus {
                ListFocus::Input => ListFocus::List,
                ListFocus::List => ListFocus::Input,
            };
        }
        KeyCode::Char(c) if app.history_focus == ListFocus::Input => {
            app.search_query.push(c);
        }
        KeyCode::Backspace if app.history_focus == ListFocus::Input => {
            app.search_query.pop();
        }
        KeyCode::Up => App::scroll_list(&mut app.history_state, app.history_results.len(), -1),
        KeyCode::Down => App::scroll_list(&mut app.history_state, app.history_results.len(), 1),
        KeyCode::Enter => {
            if let Some(idx) = app.history_state.selected() {
                let entry = app.history_results.get(idx).cloned();
                if let Some(e) = entry {
                    app.play_history_video(&e);
                }
            }
        }
        KeyCode::Esc => {
            app.mode = crate::ui::app::AppMode::Main;
            app.search_query.clear();
        }
        _ => {}
    }
}
