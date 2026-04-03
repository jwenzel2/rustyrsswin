use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct Feed {
    pub id: i64,
    pub source_id: i64,
    pub title: String,
    pub feed_url: String,
    pub site_url: Option<String>,
    pub remote_id: Option<String>,
    pub last_fetched: Option<String>,
}
