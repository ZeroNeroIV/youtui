use crate::ui::app::{App, ListFocus, PlaylistAddResponse, PlaylistPromptMode};
use crate::ui::components;
use crossterm::event::KeyCode;
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::Style,
    widgets::{Block, Borders, Padding, Paragraph, ListState},
    Frame,
};

pub fn render(f: &mut Frame, area: Rect, app: &App) {
    if let Some(prompt_mode) = app.playlist_prompt_mode {
        let title = match prompt_mode {
            PlaylistPromptMode::New => "Create New Playlist",
            PlaylistPromptMode::Import => "Import YouTube Playlist",
        };
        let subtitle = match prompt_mode {
            PlaylistPromptMode::New => "Enter name and press Enter to create, Esc to cancel",
            PlaylistPromptMode::Import => "Enter URL and press Enter to import, Esc to cancel",
        };

        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),
                Constraint::Min(0),
                Constraint::Length(3),
            ])
            .split(area);

        components::render_header(f, chunks[0], title, subtitle, &app.theme);

        let input = Paragraph::new(app.playlist_prompt.as_str())
            .block(
                Block::default()
                    .borders(Borders::NONE)
                    .padding(Padding::uniform(components::DesignTokens::PADDING_MD)),
            )
            .style(Style::default().fg(app.theme.foreground));
        f.render_widget(input, chunks[1]);

        components::render_info_bar(
            f,
            chunks[2],
            &[("Enter", "Confirm"), ("Esc", "Cancel")],
            &app.theme,
        );
        return;
    }

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(1),
            Constraint::Min(0),
            Constraint::Length(3),
        ])
        .split(area);

    if !app.playlist_videos.is_empty() {
        let playlist_name = app
            .playlist_results
            .get(app.playlist_state.selected().unwrap_or(0))
            .map(|p| p.name.as_str())
            .unwrap_or("Unknown Playlist");

        components::render_header(
            f,
            chunks[0],
            &format!("Playlist: {}", playlist_name),
            "Videos in this playlist",
            &app.theme,
        );

        components::render_divider(f, chunks[1], &app.theme, Direction::Horizontal);

        let item_height = 6 + components::DesignTokens::ITEM_GAP;
        let offset = app.playlist_videos_state.selected().unwrap_or(0);
        let visible_count = (chunks[2].height / item_height) as usize;

        for (i, video) in app.playlist_videos.iter().enumerate().skip(offset).take(visible_count) {
            let rect = Rect::new(
                chunks[2].x,
                chunks[2].y + (i - offset) as u16 * item_height,
                chunks[2].width,
                6,
            );
            let channel = video.channel.as_deref().unwrap_or("Unknown");
            let meta = format!("{} • Position {}", channel, video.position);
            let is_selected = app.playlist_videos_state.selected() == Some(i);
            let is_focused = app.playlist_focus == ListFocus::List;

            components::render_item_card(
                f,
                rect,
                &video.title,
                &meta,
                &app.theme,
                is_selected,
                is_focused,
            );
        }

        components::render_info_bar(
            f,
            chunks[3],
            &[
                ("Enter", "Play"),
                ("d", "Download"),
                ("x", "Remove"),
                ("Esc", "Back"),
                ("Ctrl+Shift+X", if app.autoplay_enabled { "Auto ON" } else { "Auto OFF" }),
            ],
            &app.theme,
        );
    } else {
        components::render_header(
            f,
            chunks[0],
            "Playlists",
            &format!("• {} playlists", app.playlist_results.len()),
            &app.theme,
        );

        components::render_divider(f, chunks[1], &app.theme, Direction::Horizontal);

        let item_height = 6 + components::DesignTokens::ITEM_GAP;
        let offset = app.playlist_state.selected().unwrap_or(0);
        let visible_count = (chunks[2].height / item_height) as usize;

        for (i, playlist) in app.playlist_results.iter().enumerate().skip(offset).take(visible_count) {
            let rect = Rect::new(
                chunks[2].x,
                chunks[2].y + (i - offset) as u16 * item_height,
                chunks[2].width,
                6,
            );
            let meta = if playlist.is_imported { "Imported" } else { "" };
            let is_selected = app.playlist_state.selected() == Some(i);
            let is_focused = app.playlist_focus == ListFocus::List;

            components::render_item_card(
                f,
                rect,
                &playlist.name,
                meta,
                &app.theme,
                is_selected,
                is_focused,
            );
        }

        components::render_info_bar(
            f,
            chunks[3],
            &[
                ("Enter", "View"),
                ("n", "New"),
                ("i", "Import"),
                ("r", "Refresh"),
                ("Shift+D", "Delete"),
                ("Esc", "Back"),
            ],
            &app.theme,
        );
    }
}

pub fn handle_event(app: &mut App, key: KeyCode) {
    if let Some(prompt_mode) = app.playlist_prompt_mode {
        match key {
            KeyCode::Char(c) => app.playlist_prompt.push(c),
            KeyCode::Backspace => { app.playlist_prompt.pop(); }
            KeyCode::Enter => {
                let prompt = app.playlist_prompt.clone();
                app.playlist_prompt_mode = None;
                app.playlist_prompt.clear();
                match prompt_mode {
                    PlaylistPromptMode::New => app.handle_create_playlist(prompt),
                    PlaylistPromptMode::Import => app.handle_import_playlist(prompt),
                }
            }
            KeyCode::Esc => {
                app.playlist_prompt_mode = None;
                app.playlist_prompt.clear();
            }
            _ => {}
        }
        return;
    }

    match key {
        KeyCode::Char('n') => {
            app.playlist_prompt_mode = Some(PlaylistPromptMode::New);
            app.playlist_prompt.clear();
        }
        KeyCode::Char('i') => {
            app.playlist_prompt_mode = Some(PlaylistPromptMode::Import);
            app.playlist_prompt.clear();
        }
        KeyCode::Char('r') => {
            if let Some(idx) = app.playlist_state.selected() {
                if let Some(playlist) = app.playlist_results.get(idx).cloned() {
                    if playlist.is_imported {
                        app.handle_refresh_playlist(&playlist);
                    }
                }
            }
        }
        KeyCode::Tab => {
            app.playlist_focus = match app.playlist_focus {
                ListFocus::Input => ListFocus::List,
                ListFocus::List => ListFocus::Input,
            };
        }
        KeyCode::Char('d') => app.handle_download_shortcut(),
        KeyCode::Char('x') => {
            if !app.playlist_videos.is_empty() {
                if let Some(idx) = app.playlist_videos_state.selected() {
                    if let Some(video) = app.playlist_videos.get(idx).cloned() {
                        app.handle_remove_from_playlist(&video);
                    }
                }
            }
        }
        KeyCode::Char('D') => {
            if app.playlist_videos.is_empty() {
                if let Some(idx) = app.playlist_state.selected() {
                    if let Some(playlist) = app.playlist_results.get(idx).cloned() {
                        app.handle_delete_playlist(&playlist);
                    }
                }
            }
        }
        KeyCode::Char(c) if app.search_focus == crate::ui::app::SearchFocus::Input => {
            app.search_query.push(c);
        }
        KeyCode::Backspace if app.search_focus == crate::ui::app::SearchFocus::Input => {
            app.search_query.pop();
        }
        KeyCode::Up => {
            if !app.playlist_videos.is_empty() {
                App::scroll_list(&mut app.playlist_videos_state, app.playlist_videos.len(), -1);
            } else {
                App::scroll_list(&mut app.playlist_state, app.playlist_results.len(), -1);
            }
        }
        KeyCode::Down => {
            if !app.playlist_videos.is_empty() {
                App::scroll_list(&mut app.playlist_videos_state, app.playlist_videos.len(), 1);
            } else {
                App::scroll_list(&mut app.playlist_state, app.playlist_results.len(), 1);
            }
        }
        KeyCode::Enter => {
            if let Some((video_id, title, channel)) = app.pending_playlist_add.take() {
                if let Some(idx) = app.playlist_state.selected() {
                    if let Some(playlist) = app.playlist_results.get(idx) {
                        let db = app.db.clone();
                        let tx = app.playlist_add_tx.clone();
                        let video_id = video_id.clone();
                        let title = title.clone();
                        let channel = channel.clone();
                        let playlist_id = playlist.id;
                        tokio::spawn(async move {
                            match db.add_to_playlist(
                                playlist_id, &video_id, &title, channel.as_deref(),
                            ) {
                                Ok(_) => {
                                    let _ = tx.send(PlaylistAddResponse::Success(video_id)).await;
                                }
                                Err(e) => {
                                    let _ = tx.send(PlaylistAddResponse::Error(e.to_string())).await;
                                }
                            }
                        });
                    }
                } else {
                    app.set_error("No playlist selected");
                }
            } else if !app.playlist_videos.is_empty() {
                if let Some(idx) = app.playlist_videos_state.selected() {
                    let video = app.playlist_videos.get(idx).cloned();
                    if let Some(v) = video {
                        app.play_playlist_video(&v);
                    }
                }
            } else if let Some(idx) = app.playlist_state.selected() {
                app.load_playlist_videos(idx);
            }
        }
        KeyCode::Esc => {
            if !app.playlist_videos.is_empty() {
                app.playlist_videos.clear();
                app.playlist_videos_state = ListState::default();
            } else {
                app.mode = crate::ui::app::AppMode::Main;
            }
        }
        _ => {}
    }
}
