use crate::ui::app::App;
use crate::ui::components;
use crossterm::event::KeyCode;
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    widgets::Paragraph,
    Frame,
};

pub fn render(f: &mut Frame, area: Rect, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(0), Constraint::Length(1)])
        .split(area);

    components::render_header(
        f, chunks[0],
        "Downloads",
        &format!("• {} files", app.downloads.len()),
        &app.theme,
    );

    if app.downloads.is_empty() {
        components::render_empty_state(
            f, chunks[1], &app.theme,
            "No downloads yet",
            "Press 'd' on any video to download it",
            Some("⬇"),
        );
    } else {
        let list_area = chunks[1];
        let row_h: u16 = 2;
        let visible = (list_area.height / row_h) as usize;
        let sel = app.downloads_state.selected().unwrap_or(0);
        let offset = if sel >= visible { sel + 1 - visible } else { 0 };
        let maxw = list_area.width.saturating_sub(2) as usize;

        for (i, rec) in app.downloads.iter().enumerate().skip(offset).take(visible) {
            let y = list_area.y + (i - offset) as u16 * row_h;
            if y + row_h > list_area.y + list_area.height { break; }
            let is_sel = sel == i;
            let icon = if rec.kind == "audio" { "🎵" } else { "🎬" };
            let title_line = format!("  {} {}", icon, rec.title);
            let meta_line = format!("       {}  ·  {}  ·  {}", rec.kind, rec.when, rec.path);
            let tstyle = if is_sel {
                Style::default().add_modifier(Modifier::REVERSED | Modifier::BOLD)
            } else {
                Style::default()
            };
            f.render_widget(
                Paragraph::new(title_line.chars().take(maxw).collect::<String>()).style(tstyle),
                Rect::new(list_area.x, y, list_area.width, 1),
            );
            f.render_widget(
                Paragraph::new(meta_line.chars().take(maxw).collect::<String>())
                    .style(Style::default().add_modifier(Modifier::DIM)),
                Rect::new(list_area.x, y + 1, list_area.width, 1),
            );
        }
    }

    let foot = Paragraph::new("  ↑/↓ navigate  ·  Enter play  ·  Esc back")
        .style(Style::default().add_modifier(Modifier::DIM));
    f.render_widget(foot, chunks[2]);
}

pub fn handle_event(app: &mut App, key: KeyCode) {
    match key {
        KeyCode::Esc => {
            app.show_keybinds_popup = false;
            app.mode = crate::ui::app::AppMode::Main;
        }
        KeyCode::Char('/') => {
            app.show_keybinds_popup = !app.show_keybinds_popup;
        }
        KeyCode::Up => {
            App::scroll_list(&mut app.downloads_state, app.downloads.len(), -1);
        }
        KeyCode::Down => {
            App::scroll_list(&mut app.downloads_state, app.downloads.len(), 1);
        }
        KeyCode::Enter => {
            if let Some(idx) = app.downloads_state.selected() {
                if let Some(rec) = app.downloads.get(idx).cloned() {
                    app.play_downloaded(&rec);
                }
            }
        }
        _ => {}
    }
}
