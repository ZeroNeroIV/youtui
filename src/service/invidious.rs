use crate::api::invidious::{InvidiousClient, InvidiousError, PlaylistDetails, Video};
use std::sync::Arc;

pub struct InvidiousService {
    client: Arc<reqwest::Client>,
    instances: Vec<String>,
}

impl InvidiousService {
    pub fn new(instances: Vec<String>) -> Self {
        Self {
            client: Arc::new(
                reqwest::Client::builder()
                    .timeout(std::time::Duration::from_secs(30))
                    .connect_timeout(std::time::Duration::from_secs(10))
                    .build()
                    .expect("valid reqwest client config"),
            ),
            instances,
        }
    }

    fn client_for(&self, base_url: &str) -> InvidiousClient {
        InvidiousClient::with_client(base_url, (*self.client).clone())
    }

    fn start_index(&self, preferred: &str) -> usize {
        let preferred = preferred.trim_end_matches('/');
        self.instances
            .iter()
            .position(|i| i.trim_end_matches('/') == preferred)
            .unwrap_or(0)
    }

    async fn with_fallback<T>(
        &self,
        preferred: &str,
        call: impl Fn(&InvidiousClient) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<T, InvidiousError>> + Send + '_>>,
    ) -> Result<(T, String), InvidiousError> {
        let start = self.start_index(preferred);
        for offset in 0..self.instances.len() {
            let idx = (start + offset) % self.instances.len();
            let url = &self.instances[idx];
            let client = self.client_for(url);
            match call(&client).await {
                Ok(result) => return Ok((result, url.clone())),
                Err(e @ (InvidiousError::BadInstance | InvidiousError::RequestFailed(_))) => {
                    tracing::warn!("Invidious instance {url} failed: {e}, trying next");
                    continue;
                }
                Err(e) => return Err(e),
            }
        }
        Err(InvidiousError::BadInstance)
    }

    pub async fn search(
        &self,
        query: &str,
        preferred: &str,
    ) -> Result<(Vec<Video>, String), InvidiousError> {
        let q = query.to_string();
        self.with_fallback(preferred, |client| {
            let q = q.clone();
            Box::pin(async move { client.search(&q).await })
        })
        .await
    }

    pub async fn get_playlist(
        &self,
        playlist_id: &str,
        preferred: &str,
    ) -> Result<(PlaylistDetails, String), InvidiousError> {
        let pid = playlist_id.to_string();
        self.with_fallback(preferred, |client| {
            let pid = pid.clone();
            Box::pin(async move { client.get_playlist(&pid).await })
        })
        .await
    }
}
