use crate::ui::app::{App, SearchFocus};
use crate::ui::components;
use crossterm::event::KeyCode;
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

pub fn render(f: &mut Frame, area: Rect, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(1),
            Constraint::Min(0),
            Constraint::Length(1),
        ])
        .split(area);

    let is_input_focused = app.search_focus == SearchFocus::Input;
    let bar_border = if is_input_focused {
        Style::default().add_modifier(Modifier::BOLD)
    } else {
        Style::default()
    };
    let prompt = if app.search_query.is_empty() {
        "  🔍  Search YouTube...".to_string()
    } else {
        format!("  🔍  {}▌", app.search_query)
    };
    let search_bar = Paragraph::new(prompt)
        .style(if is_input_focused {
            Style::default().add_modifier(Modifier::BOLD)
        } else {
            Style::default()
        })
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(bar_border),
        );
    f.render_widget(search_bar, chunks[0]);

    let status_line = if app.is_searching {
        "  ⟳  Searching…".to_string()
    } else if !app.search_results.is_empty() {
        let n = app.search_results.len();
        let sel = app.list_state.selected().map(|i| i + 1).unwrap_or(0);
        format!("  {} of {} results  ·  Tab: switch focus  ·  Enter: play  ·  s: save  ·  d: download", sel, n)
    } else if app.search_error.is_some() {
        "  ✗  Search failed".to_string()
    } else {
        "  Press Enter to search".to_string()
    };
    let status = Paragraph::new(status_line)
        .style(Style::default().add_modifier(Modifier::DIM));
    f.render_widget(status, chunks[1]);

    if app.is_searching {
        components::render_loading(f, chunks[2], "Querying Invidious…");
    } else if let Some(ref error) = app.search_error.clone() {
        components::render_error(f, chunks[2], error, Some("Try a different Invidious instance in Settings"));
    } else if app.search_results.is_empty() {
        components::render_empty_state(
            f, chunks[2], &app.theme,
            "No results",
            "Type a query above and press Enter",
            Some("🔍"),
        );
    } else {
        let row_h: u16 = 3;
        let list_area = chunks[2];
        let visible = (list_area.height / row_h) as usize;
        let selected = app.list_state.selected().unwrap_or(0);
        let offset = if selected >= visible { selected + 1 - visible } else { 0 };
        let is_list_focused = app.search_focus == SearchFocus::List;

        for (i, video) in app.search_results.iter().enumerate().skip(offset).take(visible) {
            let y = list_area.y + (i - offset) as u16 * row_h;
            if y + row_h > list_area.y + list_area.height { break; }

            let is_sel = selected == i;
            let channel = video.author.as_deref().unwrap_or("Unknown");
            let duration = video.length_seconds
                .map(|s| {
                    let h = s / 3600;
                    let m = (s % 3600) / 60;
                    let sec = s % 60;
                    if h > 0 { format!("{}:{:02}:{:02}", h, m, sec) }
                    else { format!("{}:{:02}", m, sec) }
                })
                .unwrap_or_else(|| "?:??".to_string());
            let views = video.view_count
                .map(|v| {
                    if v >= 1_000_000 { format!("{:.1}M views", v as f64 / 1_000_000.0) }
                    else if v >= 1_000 { format!("{:.0}K views", v as f64 / 1_000.0) }
                    else { format!("{} views", v) }
                })
                .unwrap_or_default();
            let date = video.published_text.as_deref().unwrap_or("");

            let idx_label = format!("{:>2}. ", i + 1);
            let title_prefix = if is_sel && is_list_focused { "▶ " } else { "  " };
            let title_text = format!("{}{}{}", idx_label, title_prefix, video.title);
            let max_w = list_area.width.saturating_sub(2) as usize;
            let title_display: String = title_text.chars().take(max_w).collect();

            let title_style = if is_sel && is_list_focused {
                Style::default().add_modifier(Modifier::REVERSED | Modifier::BOLD)
            } else if is_sel {
                Style::default().add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };

            let meta_parts: Vec<&str> = [channel, &duration, &views, date]
                .iter().filter(|s| !s.is_empty()).copied().collect();
            let meta_text = format!("      {}", meta_parts.join("  ·  "));
            let meta_display: String = meta_text.chars().take(max_w).collect();

            let title_row = Rect::new(list_area.x, y, list_area.width, 1);
            let meta_row = Rect::new(list_area.x, y + 1, list_area.width, 1);

            f.render_widget(
                Paragraph::new(title_display).style(title_style),
                title_row,
            );
            f.render_widget(
                Paragraph::new(meta_display)
                    .style(Style::default().add_modifier(Modifier::DIM)),
                meta_row,
            );
        }

        if app.search_results.len() > visible {
            let total = app.search_results.len();
            let bar_h = (list_area.height as usize * visible / total).max(1) as u16;
            let bar_y = list_area.y + (list_area.height as usize * offset / total) as u16;
            for dy in 0..list_area.height {
                let in_thumb = dy >= (bar_y - list_area.y) && dy < (bar_y - list_area.y + bar_h);
                let ch = if in_thumb { "█" } else { "░" };
                let r = Rect::new(list_area.x + list_area.width - 1, list_area.y + dy, 1, 1);
                f.render_widget(Paragraph::new(ch), r);
            }
        }
    }

    let keys = Paragraph::new(
        "  Enter play  ·  Tab focus  ·  s save  ·  d download  ·  a playlist  ·  Esc back"
    )
    .style(Style::default().add_modifier(Modifier::DIM))
    .block(Block::default().borders(Borders::TOP));
    f.render_widget(keys, chunks[3]);
}

pub fn handle_event(app: &mut App, key: KeyCode) {
    match key {
        KeyCode::Char('d') if app.search_focus == SearchFocus::List => {
            app.handle_download_shortcut();
        }
        KeyCode::Char('s') if app.search_focus == SearchFocus::List => {
            app.trigger_save();
        }
        KeyCode::Char('a') if app.search_focus == SearchFocus::List => {
            app.trigger_add_to_playlist();
        }
        KeyCode::Char(c) if app.search_focus == SearchFocus::Input => {
            app.search_query.push(c);
            app.search_results.clear();
            app.list_state = ratatui::widgets::ListState::default();
            app.list_state.select(Some(0));
        }
        KeyCode::Backspace if app.search_focus == SearchFocus::Input => {
            app.search_query.pop();
            app.search_results.clear();
            app.list_state = ratatui::widgets::ListState::default();
            app.list_state.select(Some(0));
        }
        KeyCode::Up if app.search_focus == SearchFocus::List => {
            App::scroll_list(&mut app.list_state, app.search_results.len(), -1);
        }
        KeyCode::Down if app.search_focus == SearchFocus::List => {
            App::scroll_list(&mut app.list_state, app.search_results.len(), 1);
        }
        KeyCode::Esc => {
            app.mode = crate::ui::app::AppMode::Main;
        }
        KeyCode::Enter if app.search_focus == SearchFocus::Input => {
            if !app.search_query.is_empty() {
                app.trigger_search();
            }
        }
        KeyCode::Enter => {
            if !app.search_results.is_empty() {
                if let Some(idx) = app.list_state.selected() {
                    if let Some(video) = app.search_results.get(idx).cloned() {
                        app.play_search_video(&video);
                    }
                }
            }
        }
        KeyCode::Tab => {
            app.search_focus = match app.search_focus {
                SearchFocus::Input => SearchFocus::List,
                SearchFocus::List => SearchFocus::Input,
            };
        }
        _ => {}
    }
}
