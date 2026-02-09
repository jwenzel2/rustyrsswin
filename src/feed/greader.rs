use reqwest::blocking::Client;
use serde_json::Value;

use crate::models::{Article, Feed};

/// Create an HTTP client configured for GReader API use.
/// Uses HTTP/1.1 with title-case headers for Apache/PHP compatibility.
fn make_client() -> Client {
    Client::builder()
        .timeout(std::time::Duration::from_secs(30))
        .danger_accept_invalid_certs(true)
        .http1_title_case_headers()
        .user_agent("RustyRSS/0.1")
        .build()
        .expect("Failed to create HTTP client")
}

/// Build an authenticated GET request.
fn auth_get(client: &Client, url: &str, token: &str) -> reqwest::Result<reqwest::blocking::Response> {
    client
        .get(url)
        .header("Authorization", format!("GoogleLogin auth={token}"))
        .send()
}

fn auth_post(client: &Client, url: &str, token: &str, form: &[(&str, &str)]) -> reqwest::Result<reqwest::blocking::Response> {
    client
        .post(url)
        .header("Authorization", format!("GoogleLogin auth={token}"))
        .form(form)
        .send()
}

/// Try to find the correct GReader API base URL and authenticate.
fn resolve_api_base(client: &Client, server_url: &str, username: &str, password: &str) -> Result<(String, String), String> {
    let base = server_url.trim_end_matches('/');

    let candidates = [
        base.to_string(),
        format!("{base}/api/greader.php"),
        format!("{base}/p/api/greader.php"),
        format!("{base}/google-reader"),
    ];

    for candidate in &candidates {
        let url = format!("{candidate}/accounts/ClientLogin");
        log::debug!("Trying GReader auth at: {url}");

        let response = match client
            .post(&url)
            .form(&[("Email", username), ("Passwd", password)])
            .send()
        {
            Ok(r) => r,
            Err(e) => {
                log::debug!("Connection error for {candidate}: {e}");
                continue;
            }
        };

        let status = response.status();
        log::debug!("Auth at {candidate} returned {status}");
        if !status.is_success() {
            continue;
        }

        let text = match response.text() {
            Ok(t) => t,
            Err(_) => continue,
        };

        for line in text.lines() {
            if let Some(token) = line.strip_prefix("Auth=") {
                let token = token.trim().to_string();
                if token.is_empty() {
                    continue;
                }
                log::debug!("GReader API base resolved to: {candidate}");
                return Ok((candidate.clone(), token));
            }
        }
    }

    Err("Authentication failed: could not find a working GReader API endpoint. \
         For FreshRSS, try using the URL: https://your-server/api/greader.php".to_string())
}

pub fn authenticate(server_url: &str, username: &str, password: &str) -> Result<(String, String), String> {
    let client = make_client();
    resolve_api_base(&client, server_url, username, password)
}

pub fn fetch_subscriptions(api_base: &str, auth_token: &str) -> Result<Vec<Feed>, String> {
    let client = make_client();
    let url = format!(
        "{}/reader/api/0/subscription/list?output=json",
        api_base.trim_end_matches('/')
    );

    let response = auth_get(&client, &url, auth_token)
        .map_err(|e| format!("Failed to fetch subscriptions: {e}"))?;

    let status = response.status();
    let body = response
        .text()
        .map_err(|e| format!("Failed to read subscriptions response: {e}"))?;

    if !status.is_success() {
        return Err(format!("Server returned HTTP {status}: {}", &body[..body.len().min(200)]));
    }

    let json: Value = serde_json::from_str(&body)
        .map_err(|e| format!("Failed to parse subscriptions JSON: {e}"))?;

    let subscriptions = json
        .get("subscriptions")
        .and_then(|v| v.as_array())
        .ok_or_else(|| "Response missing 'subscriptions' array".to_string())?;

    let mut feeds = Vec::new();
    for sub in subscriptions {
        let id = sub.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string();
        let title = sub.get("title").and_then(|v| v.as_str()).unwrap_or("Untitled").to_string();
        let feed_url = sub.get("url").and_then(|v| v.as_str()).unwrap_or("").to_string();
        let html_url = sub.get("htmlUrl").and_then(|v| v.as_str()).map(|s| s.to_string());

        if id.is_empty() {
            continue;
        }

        feeds.push(Feed {
            id: 0,
            source_id: 0,
            title,
            feed_url,
            site_url: html_url,
            remote_id: Some(id),
            last_fetched: None,
        });
    }

    Ok(feeds)
}

pub fn fetch_stream_contents(
    api_base: &str,
    auth_token: &str,
    feed_remote_id: &str,
    count: u32,
) -> Result<Vec<Article>, String> {
    let client = make_client();
    let url = format!(
        "{}/reader/api/0/stream/contents/{}?n={}&output=json",
        api_base.trim_end_matches('/'),
        feed_remote_id,
        count
    );

    let response = auth_get(&client, &url, auth_token)
        .map_err(|e| format!("Failed to fetch stream: {e}"))?;

    let body = response
        .text()
        .map_err(|e| format!("Failed to read stream response: {e}"))?;

    let json: Value =
        serde_json::from_str(&body).map_err(|e| format!("Failed to parse stream JSON: {e}"))?;

    let items = json
        .get("items")
        .and_then(|v| v.as_array())
        .ok_or_else(|| "Response missing 'items' array".to_string())?;

    let mut articles = Vec::new();
    for item in items {
        let id = item.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string();
        let title = item.get("title").and_then(|v| v.as_str()).unwrap_or("Untitled").to_string();
        let author = item.get("author").and_then(|v| v.as_str()).map(|s| s.to_string());

        // FreshRSS puts content in summary.content or content.content
        let raw_content = item
            .get("summary")
            .and_then(|v| v.get("content"))
            .and_then(|v| v.as_str())
            .or_else(|| {
                item.get("content")
                    .and_then(|v| v.get("content"))
                    .and_then(|v| v.as_str())
            });

        let summary = raw_content.map(|html| {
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
        let content = raw_content.map(|html| ammonia::clean(html));

        // FreshRSS uses "alternate" not "canonical" for article links
        let article_url = item
            .get("canonical")
            .and_then(|v| v.as_array())
            .and_then(|a| a.first())
            .and_then(|v| v.get("href"))
            .and_then(|v| v.as_str())
            .or_else(|| {
                item.get("alternate")
                    .and_then(|v| v.as_array())
                    .and_then(|a| a.first())
                    .and_then(|v| v.get("href"))
                    .and_then(|v| v.as_str())
            })
            .map(|s| s.to_string());

        // FreshRSS can use timestampUsec (string) or published/updated (integer seconds)
        let published = item
            .get("timestampUsec")
            .and_then(|v| v.as_str())
            .and_then(|ts| ts.parse::<i64>().ok())
            .map(|usec| usec / 1_000_000)
            .or_else(|| {
                item.get("published")
                    .or_else(|| item.get("updated"))
                    .and_then(|v| v.as_i64())
            })
            .and_then(|secs| {
                chrono::DateTime::from_timestamp(secs, 0).map(|dt| dt.to_rfc3339())
            });

        if id.is_empty() {
            continue;
        }

        articles.push(Article {
            id: 0,
            feed_id: 0,
            remote_id: Some(id),
            title,
            author,
            summary,
            content,
            url: article_url,
            published,
            is_read: false,
            is_saved: false,
            feed_title: None,
        });
    }

    Ok(articles)
}

pub fn mark_as_read(api_base: &str, auth_token: &str, item_id: &str) -> Result<(), String> {
    let client = make_client();
    let url = format!(
        "{}/reader/api/0/edit-tag",
        api_base.trim_end_matches('/')
    );

    auth_post(&client, &url, auth_token, &[
        ("i", item_id),
        ("a", "user/-/state/com.google/read"),
    ])
    .map_err(|e| format!("Failed to mark as read: {e}"))?;

    Ok(())
}
