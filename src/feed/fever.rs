use md5::{Digest, Md5};
use reqwest::blocking::Client;
use serde::Deserialize;

use crate::models::{Article, Feed};

pub fn compute_api_key(username: &str, password: &str) -> String {
    let input = format!("{username}:{password}");
    let mut hasher = Md5::new();
    hasher.update(input.as_bytes());
    format!("{:x}", hasher.finalize())
}

#[derive(Deserialize)]
struct FeverResponse {
    api_version: Option<i32>,
    auth: Option<i32>,
    #[serde(default)]
    feeds: Vec<FeverFeed>,
    #[serde(default)]
    items: Vec<FeverItem>,
}

#[derive(Deserialize)]
struct FeverFeed {
    id: i64,
    title: String,
    url: String,
    site_url: Option<String>,
}

#[derive(Deserialize)]
struct FeverItem {
    id: i64,
    feed_id: i64,
    title: String,
    author: Option<String>,
    html: Option<String>,
    url: Option<String>,
    created_on_time: Option<i64>,
    is_read: Option<i32>,
    is_saved: Option<i32>,
}

pub fn verify_auth(server_url: &str, api_key: &str) -> Result<bool, String> {
    let client = Client::builder().danger_accept_invalid_certs(true).build().unwrap();
    let url = format!("{}/?api", server_url.trim_end_matches('/'));

    let response: FeverResponse = client
        .post(&url)
        .form(&[("api_key", api_key)])
        .send()
        .map_err(|e| format!("Fever auth request failed: {e}"))?
        .json()
        .map_err(|e| format!("Failed to parse Fever response: {e}"))?;

    Ok(response.auth == Some(1))
}

pub fn fetch_feeds(server_url: &str, api_key: &str) -> Result<Vec<Feed>, String> {
    let client = Client::builder().danger_accept_invalid_certs(true).build().unwrap();
    let url = format!("{}/?api&feeds", server_url.trim_end_matches('/'));

    let response: FeverResponse = client
        .post(&url)
        .form(&[("api_key", api_key)])
        .send()
        .map_err(|e| format!("Failed to fetch Fever feeds: {e}"))?
        .json()
        .map_err(|e| format!("Failed to parse Fever feeds: {e}"))?;

    Ok(response
        .feeds
        .into_iter()
        .map(|f| Feed {
            id: 0,
            source_id: 0,
            title: f.title,
            feed_url: f.url,
            site_url: f.site_url,
            remote_id: Some(f.id.to_string()),
            last_fetched: None,
        })
        .collect())
}

pub fn fetch_items(
    server_url: &str,
    api_key: &str,
    since_id: Option<i64>,
) -> Result<Vec<Article>, String> {
    let client = Client::builder().danger_accept_invalid_certs(true).build().unwrap();
    let mut all_articles = Vec::new();
    let mut current_since = since_id.unwrap_or(0);

    loop {
        let url = format!(
            "{}/?api&items&since_id={}",
            server_url.trim_end_matches('/'),
            current_since
        );

        let response: FeverResponse = client
            .post(&url)
            .form(&[("api_key", api_key)])
            .send()
            .map_err(|e| format!("Failed to fetch Fever items: {e}"))?
            .json()
            .map_err(|e| format!("Failed to parse Fever items: {e}"))?;

        if response.items.is_empty() {
            break;
        }

        let max_id = response.items.iter().map(|i| i.id).max().unwrap_or(0);

        for item in response.items {
            let raw_html = item.html.as_deref();
            let summary = raw_html.map(|html| {
                let text = html2text::from_read(html.as_bytes(), 200).unwrap_or_default();
                let trimmed: String = text
                    .lines()
                    .map(|l| l.trim())
                    .filter(|l| !l.is_empty())
                    .collect::<Vec<_>>()
                    .join(" ");
                if trimmed.len() > 500 {
                    let end = trimmed.floor_char_boundary(497);
                    format!("{}...", &trimmed[..end])
                } else {
                    trimmed
                }
            });
            let content = raw_html.map(|html| ammonia::clean(html));
            let published = item.created_on_time.and_then(|ts| {
                chrono::DateTime::from_timestamp(ts, 0).map(|dt| dt.to_rfc3339())
            });

            all_articles.push(Article {
                id: 0,
                feed_id: item.feed_id,
                remote_id: Some(item.id.to_string()),
                title: item.title,
                author: item.author,
                summary,
                content,
                url: item.url,
                published,
                is_read: item.is_read == Some(1),
                is_saved: item.is_saved == Some(1),
                feed_title: None,
            });
        }

        current_since = max_id;

        // Fever returns max 50 items at a time
        if all_articles.len() >= 500 {
            break; // Safety limit for initial sync
        }
    }

    Ok(all_articles)
}

pub fn mark_as_read(server_url: &str, api_key: &str, item_id: &str) -> Result<(), String> {
    let client = Client::builder().danger_accept_invalid_certs(true).build().unwrap();
    let url = format!(
        "{}/?api&mark=item&as=read&id={}",
        server_url.trim_end_matches('/'),
        item_id
    );

    client
        .post(&url)
        .form(&[("api_key", api_key)])
        .send()
        .map_err(|e| format!("Failed to mark as read: {e}"))?;

    Ok(())
}

pub fn mark_as_saved(server_url: &str, api_key: &str, item_id: &str, saved: bool) -> Result<(), String> {
    let action = if saved { "saved" } else { "unsaved" };
    let client = Client::builder().danger_accept_invalid_certs(true).build().unwrap();
    let url = format!(
        "{}/?api&mark=item&as={}&id={}",
        server_url.trim_end_matches('/'),
        action,
        item_id
    );

    client
        .post(&url)
        .form(&[("api_key", api_key)])
        .send()
        .map_err(|e| format!("Failed to mark as {action}: {e}"))?;

    Ok(())
}
