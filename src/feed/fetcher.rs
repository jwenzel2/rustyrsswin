use feed_rs::parser;
use reqwest::blocking::Client;

use crate::models::Article;

pub struct FetchedFeed {
    pub title: String,
    pub site_url: Option<String>,
    pub articles: Vec<Article>,
}

pub fn fetch_feed(url: &str) -> Result<FetchedFeed, String> {
    let client = Client::builder()
        .timeout(std::time::Duration::from_secs(30))
        .danger_accept_invalid_certs(true)
        .build()
        .map_err(|e| format!("Failed to create HTTP client: {e}"))?;

    let response = client
        .get(url)
        .header("User-Agent", "RustyRSS/0.1")
        .send()
        .map_err(|e| format!("Failed to fetch feed: {e}"))?;

    let bytes = response
        .bytes()
        .map_err(|e| format!("Failed to read response: {e}"))?;

    let feed = parser::parse(&bytes[..])
        .map_err(|e| format!("Failed to parse feed: {e}"))?;

    let title = feed
        .title
        .map(|t| t.content)
        .unwrap_or_else(|| "Untitled Feed".to_string());

    let site_url = feed.links.first().map(|l| l.href.clone());

    let articles: Vec<Article> = feed
        .entries
        .iter()
        .map(|entry| {
            let entry_title = entry
                .title
                .as_ref()
                .map(|t| t.content.clone())
                .unwrap_or_else(|| "Untitled".to_string());

            let author = entry
                .authors
                .first()
                .map(|a| a.name.clone());

            let raw_content = entry
                .content
                .as_ref()
                .and_then(|c| c.body.clone())
                .or_else(|| entry.summary.as_ref().map(|s| s.content.clone()));

            let summary = raw_content.as_deref().map(strip_html);
            let content = raw_content.as_deref().map(sanitize_html);

            let article_url = entry.links.first().map(|l| l.href.clone());

            let published = entry
                .published
                .or(entry.updated)
                .map(|dt| dt.to_rfc3339());

            Article {
                id: 0,
                feed_id: 0, // Will be set when inserting
                remote_id: Some(entry.id.clone()),
                title: entry_title,
                author,
                summary,
                content,
                url: article_url,
                published,
                is_read: false,
                is_saved: false,
                feed_title: None,
            }
        })
        .collect();

    Ok(FetchedFeed {
        title,
        site_url,
        articles,
    })
}

fn strip_html(html: &str) -> String {
    let text = html2text::from_read(html.as_bytes(), 200).unwrap_or_default();
    // Trim and collapse whitespace
    let trimmed: String = text
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    // Limit summary length
    if trimmed.len() > 500 {
        let end = trimmed.floor_char_boundary(497);
        format!("{}...", &trimmed[..end])
    } else {
        trimmed
    }
}

fn sanitize_html(html: &str) -> String {
    ammonia::clean(html)
}
