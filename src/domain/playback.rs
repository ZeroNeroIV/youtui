#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaylistCategory {
    History,
    Saved,
    Search,
    Main,
    Playlist,
}

impl PlaylistCategory {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::History => "history",
            Self::Saved => "saved",
            Self::Search => "search",
            Self::Main => "main",
            Self::Playlist => "playlist",
        }
    }
}

#[derive(Debug, Clone)]
pub struct VideoQueueItem {
    pub video_id: String,
    pub title: String,
    pub channel: Option<String>,
}

#[derive(Debug, Clone)]
pub struct PlaybackContext {
    pub category: PlaylistCategory,
    pub index: usize,
    pub total: usize,
    pub video_id: String,
    pub title: String,
    pub channel: Option<String>,
    pub queue_next: Option<VideoQueueItem>,
}
