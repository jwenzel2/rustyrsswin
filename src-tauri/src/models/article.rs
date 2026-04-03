use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct Article {
    pub id: i64,
    pub feed_id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remote_id: Option<String>,
    pub title: String,
    pub author: Option<String>,
    pub summary: Option<String>,
    pub content: Option<String>,
    pub url: Option<String>,
    pub published: Option<String>,
    pub is_read: bool,
    pub is_saved: bool,
    pub feed_title: Option<String>,
}

impl Default for Article {
    fn default() -> Self {
        Self {
            id: 0,
            feed_id: 0,
            remote_id: None,
            title: String::new(),
            author: None,
            summary: None,
            content: None,
            url: None,
            published: None,
            is_read: false,
            is_saved: false,
            feed_title: None,
        }
    }
}
