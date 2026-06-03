use crate::ui::app::{ActiveBlock, App, AppMode, ListFocus, load_downloads};
use crate::ui::components;
use crossterm::event::KeyCode;
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::Style,
    widgets::{Block, Borders, Clear, ListState, Paragraph},
    Frame,
};

pub fn render(f: &mut Frame, area: Rect, app: &App) {
    let content_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(3)])
        .split(area);

    let ascii_art = r##"

  ██╗   ██╗ ██████╗ ██╗   ██╗████████╗██╗   ██╗██╗
  ╚██╗ ██╔╝██╔═══██╗██║   ██║╚══██╔══╝██║   ██║██║
   ╚████╔╝ ██║   ██║██║   ██║   ██║   ██║   ██║██║
    ╚██╔╝  ██║   ██║██║   ██║   ██║   ██║   ██║██║
     ██║   ╚██████╔╝╚██████╔╝   ██║   ╚██████╔╝██║
     ╚═╝    ╚═════╝  ╚═════╝    ╚═╝    ╚═════╝ ╚═╝

  ╔══════════════════════════════════════════════════════╗
  ║   ▶  YouTube Terminal Interface — no browser needed  ║
  ║                                                      ║
  ║  [s] Search   [h] History   [v] Saved                ║
  ║  [p] Playlists              [q] Quit                 ║
  ╚══════════════════════════════════════════════════════╝
"##;

    let art_paragraph = Paragraph::new(ascii_art)
        .style(Style::default().fg(app.theme.accent))
        .alignment(ratatui::layout::Alignment::Center);
    f.render_widget(art_paragraph, content_chunks[0]);

    components::render_info_bar(
        f,
        content_chunks[1],
        &[("Theme", &app.theme.name)],
        &app.theme,
    );

    if app.show_context_menu {
        let area = Rect::new(app.context_menu_pos.0, app.context_menu_pos.1, 20, 6);
        let menu = Paragraph::new("1. Play\n2. Save\n3. Download\n4. Add to Playlist\n5. Cancel")
            .block(
                Block::default()
                    .title("Options")
                    .borders(Borders::LEFT)
                    .border_style(app.theme.accent),
            );
        f.render_widget(Clear, area);
        f.render_widget(menu, area);
    }

    if app.current_error.is_some() {
        render_error_overlay(f, area, app);
    } else if app.is_loading {
        render_loading_overlay(f, area, app);
    }
}

fn render_error_overlay(f: &mut Frame, area: Rect, app: &App) {
    if let Some(ref error) = app.current_error {
        let suggestion = app.current_suggestion.as_deref();
        components::render_error(f, area, error, suggestion);
    }
}

fn render_loading_overlay(f: &mut Frame, area: Rect, app: &App) {
    if app.is_loading {
        components::render_loading(f, area, &app.loading_message);
    }
}

pub fn handle_event(app: &mut App, key: KeyCode) {
    match key {
        KeyCode::Char('q') => {
            let player = app.player.clone();
            app.should_quit = true;
            tokio::spawn(async move {
                let _ = player.stop().await;
            });
        }
        KeyCode::Char('s') => {
            app.mode = AppMode::Search;
            app.search_query.clear();
            app.search_results.clear();
            app.search_error = None;
        }
        KeyCode::Char('h') => {
            app.mode = AppMode::History;
            app.history_results = app.db.get_history(100).unwrap_or_default();
            app.history_state = ListState::default();
            if !app.history_results.is_empty() {
                app.history_state.select(Some(0));
                app.history_focus = ListFocus::List;
            }
        }
        KeyCode::Char('v') => {
            app.mode = AppMode::Saved;
            app.saved_results = app.db.get_saved_videos().unwrap_or_default();
            app.saved_state = ListState::default();
            if !app.saved_results.is_empty() {
                app.saved_state.select(Some(0));
                app.saved_focus = ListFocus::List;
            }
        }
        KeyCode::Char('p') => {
            app.mode = AppMode::Playlist;
            app.playlist_results = app.db.get_playlists().unwrap_or_default();
            app.playlist_state = ListState::default();
            if !app.playlist_results.is_empty() {
                app.playlist_state.select(Some(0));
                app.playlist_focus = ListFocus::List;
            }
            app.playlist_videos.clear();
            app.playlist_videos_state = ListState::default();
            app.playlist_prompt.clear();
            app.playlist_prompt_mode = None;
        }
        KeyCode::Esc => {
            app.show_context_menu = false;
            app.show_keybinds_popup = false;
        }
        KeyCode::Char('/') => {
            app.show_keybinds_popup = !app.show_keybinds_popup;
        }
        KeyCode::Enter => {
            if app.active_block == ActiveBlock::Sidebar {
                if let Some(idx) = app.sidebar_state.selected() {
                    match app.sidebar_items[idx].as_str() {
                        "Search" => {
                            app.mode = AppMode::Search;
                            app.search_query.clear();
                            app.search_results.clear();
                            app.search_error = None;
                        }
                        "History" => {
                            app.mode = AppMode::History;
                            app.history_results = app.db.get_history(100).unwrap_or_default();
                            app.history_state = ListState::default();
                            if !app.history_results.is_empty() {
                                app.history_state.select(Some(0));
                                app.history_focus = ListFocus::List;
                            }
                        }
                        "Saved" => {
                            app.mode = AppMode::Saved;
                            app.saved_results = app.db.get_saved_videos().unwrap_or_default();
                            app.saved_state = ListState::default();
                            if !app.saved_results.is_empty() {
                                app.saved_state.select(Some(0));
                                app.saved_focus = ListFocus::List;
                            }
                        }
                        "Playlists" => {
                            app.mode = AppMode::Playlist;
                            app.playlist_results = app.db.get_playlists().unwrap_or_default();
                            app.playlist_state = ListState::default();
                            if !app.playlist_results.is_empty() {
                                app.playlist_state.select(Some(0));
                                app.playlist_focus = ListFocus::List;
                            }
                            app.playlist_videos.clear();
                            app.playlist_videos_state = ListState::default();
                            app.playlist_prompt.clear();
                            app.playlist_prompt_mode = None;
                        }
                        "Downloads" => {
                            app.mode = AppMode::Downloads;
                            app.downloads = load_downloads();
                            if !app.downloads.is_empty() && app.downloads_state.selected().is_none() {
                                app.downloads_state.select(Some(0));
                            }
                        }
                        "Settings" => app.mode = AppMode::Settings,
                        _ => {}
                    }
                }
            }
        }
        KeyCode::Up => app.scroll_up(),
        KeyCode::Down => app.scroll_down(),
        KeyCode::Tab => {
            if app.active_block == ActiveBlock::Sidebar {
                app.active_block = ActiveBlock::Content;
            } else {
                app.active_block = ActiveBlock::Sidebar;
            }
        }
        _ => {}
    }
}
