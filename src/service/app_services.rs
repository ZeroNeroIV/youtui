use crate::download::downloader::DownloadProgress;
use crate::player::mpv::PlaybackNotification;
use crate::service::invidious::InvidiousService;
use crate::ui::app::{PlaylistAddResponse, PlaylistResponse, SavedResponse, SearchResponse};
use std::sync::Arc;

pub struct AppChannels {
    pub search_tx: tokio::sync::mpsc::Sender<SearchResponse>,
    pub search_rx: tokio::sync::mpsc::Receiver<SearchResponse>,
    pub saved_tx: tokio::sync::mpsc::Sender<SavedResponse>,
    pub saved_rx: tokio::sync::mpsc::Receiver<SavedResponse>,
    pub playlist_tx: tokio::sync::mpsc::Sender<PlaylistResponse>,
    pub playlist_rx: tokio::sync::mpsc::Receiver<PlaylistResponse>,
    pub playlist_add_tx: tokio::sync::mpsc::Sender<PlaylistAddResponse>,
    pub playlist_add_rx: tokio::sync::mpsc::Receiver<PlaylistAddResponse>,
    pub settings_tx: tokio::sync::mpsc::Sender<String>,
    pub settings_rx: tokio::sync::mpsc::Receiver<String>,
    pub download_tx: tokio::sync::mpsc::Sender<DownloadProgress>,
    pub download_rx: tokio::sync::mpsc::Receiver<DownloadProgress>,
    pub playback_ended_tx: tokio::sync::mpsc::Sender<()>,
    pub playback_ended_rx: tokio::sync::mpsc::Receiver<()>,
    pub notification_tx: tokio::sync::broadcast::Sender<PlaybackNotification>,
    pub playback_notif_rx: tokio::sync::broadcast::Receiver<PlaybackNotification>,
}

impl Default for AppChannels {
    fn default() -> Self {
        Self::new()
    }
}

impl AppChannels {
    pub fn new() -> Self {
        let (search_tx, search_rx) = tokio::sync::mpsc::channel(10);
        let (saved_tx, saved_rx) = tokio::sync::mpsc::channel(10);
        let (playlist_tx, playlist_rx) = tokio::sync::mpsc::channel(10);
        let (playlist_add_tx, playlist_add_rx) = tokio::sync::mpsc::channel(10);
        let (settings_tx, settings_rx) = tokio::sync::mpsc::channel(10);
        let (download_tx, download_rx) = tokio::sync::mpsc::channel(10);
        let (playback_ended_tx, playback_ended_rx) = tokio::sync::mpsc::channel(1);
        let (notif_tx, _notif_rx) = tokio::sync::broadcast::channel(16);
        Self {
            search_tx,
            search_rx,
            saved_tx,
            saved_rx,
            playlist_tx,
            playlist_rx,
            playlist_add_tx,
            playlist_add_rx,
            settings_tx,
            settings_rx,
            download_tx,
            download_rx,
            playback_ended_tx,
            playback_ended_rx,
            notification_tx: notif_tx.clone(),
            playback_notif_rx: notif_tx.subscribe(),
        }
    }
}

pub struct AppServices {
    pub invidious: Arc<InvidiousService>,
    pub channels: AppChannels,
}

impl AppServices {
    pub fn new(invidious_instances: Vec<String>) -> Self {
        Self {
            invidious: Arc::new(InvidiousService::new(invidious_instances)),
            channels: AppChannels::new(),
        }
    }
}
