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
    let filtered = app.filter_by_query(&app.saved_results);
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
        "Saved",
        &format!("• {} items", filtered.len()),
        &app.theme,
    );

    let display_text = if app.search_query.is_empty() {
        "Filter saved...".to_string()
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
            "Saved",
            components::ErrorCategory::EmptySaved.message(),
            Some("🔖"),
        );
    } else {
        let item_height = 6 + components::DesignTokens::ITEM_GAP;
        let offset = app.saved_state.selected().unwrap_or(0);
        let visible_count = (chunks[2].height / item_height) as usize;

        for (i, entry) in filtered.iter().enumerate().skip(offset).take(visible_count) {
            let rect = Rect::new(
                chunks[2].x,
                chunks[2].y + (i - offset) as u16 * item_height,
                chunks[2].width,
                6,
            );
            let channel = entry.channel.as_deref().unwrap_or("Unknown");
            let meta = format!("{} • Saved {}", channel, entry.saved_at);
            let is_selected = app.saved_state.selected() == Some(i);
            let is_focused = app.saved_focus == ListFocus::List;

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
        KeyCode::Char('s') => {
            if let Some(idx) = app.saved_state.selected() {
                if let Some(video) = app.saved_results.get(idx) {
                    if let Err(e) = app.db.unsave_video(&video.video_id) {
                        app.set_error(format!("Failed to unsave video: {}", e));
                    } else {
                        app.saved_results = app.db.get_saved_videos().unwrap_or_default();
                        app.saved_state = ratatui::widgets::ListState::default();
                        app.saved_state.select(Some(0));
                    }
                }
            }
        }
        KeyCode::Char('d') => app.handle_download_shortcut(),
        KeyCode::Tab => {
            app.saved_focus = match app.saved_focus {
                ListFocus::Input => ListFocus::List,
                ListFocus::List => ListFocus::Input,
            };
        }
        KeyCode::Char(c) if app.saved_focus == ListFocus::Input => {
            app.search_query.push(c);
        }
        KeyCode::Backspace if app.saved_focus == ListFocus::Input => {
            app.search_query.pop();
        }
        KeyCode::Up => App::scroll_list(&mut app.saved_state, app.saved_results.len(), -1),
        KeyCode::Down => App::scroll_list(&mut app.saved_state, app.saved_results.len(), 1),
        KeyCode::Enter => {
            if let Some(idx) = app.saved_state.selected() {
                let video = app.saved_results.get(idx).cloned();
                if let Some(v) = video {
                    app.play_saved_video(&v);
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
