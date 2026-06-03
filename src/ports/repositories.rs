use crate::domain::models::{HistoryEntry, Playlist, PlaylistVideo, SavedVideo};

pub trait HistoryRepository: Send + Sync {
    fn add_to_history(&self, video_id: &str, title: &str, channel: Option<&str>) -> Result<i64, crate::error::AppError>;
    fn get_history(&self, limit: i64) -> Result<Vec<HistoryEntry>, crate::error::AppError>;
    fn clear_history(&self) -> Result<(), crate::error::AppError>;
}

pub trait SavedRepository: Send + Sync {
    fn save_video(&self, video_id: &str, title: &str, channel: Option<&str>) -> Result<i64, crate::error::AppError>;
    fn get_saved_videos(&self) -> Result<Vec<SavedVideo>, crate::error::AppError>;
    fn unsave_video(&self, video_id: &str) -> Result<(), crate::error::AppError>;
}

pub trait PlaylistRepository: Send + Sync {
    fn create_playlist(&self, name: &str) -> Result<i64, crate::error::AppError>;
    fn get_playlists(&self) -> Result<Vec<Playlist>, crate::error::AppError>;
    fn delete_playlist(&self, id: i64) -> Result<(), crate::error::AppError>;
    fn add_to_playlist(
        &self,
        playlist_id: i64,
        video_id: &str,
        title: &str,
        channel: Option<&str>,
    ) -> Result<i64, crate::error::AppError>;
    fn get_playlist_videos(&self, playlist_id: i64) -> Result<Vec<PlaylistVideo>, crate::error::AppError>;
    fn remove_from_playlist(&self, playlist_id: i64, video_id: i64) -> Result<(), crate::error::AppError>;
    fn create_imported_playlist(&self, name: &str, youtube_id: &str) -> Result<i64, crate::error::AppError>;
    fn get_playlist_by_youtube_id(&self, youtube_id: &str) -> Result<Option<Playlist>, crate::error::AppError>;
    fn sync_imported_playlist(
        &self,
        playlist_id: i64,
        video_id: &str,
        title: &str,
        channel: Option<&str>,
    ) -> Result<i64, crate::error::AppError>;
    fn clear_imported_playlist(&self, playlist_id: i64) -> Result<(), crate::error::AppError>;
}
