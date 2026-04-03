use serde::Serialize;
use tauri::Emitter;
use url::Url;

use crate::feed::{fetcher, fever, greader};
use crate::models::source::{ServerCredentials, SourceType};
use crate::models::{Article, Feed, Source};
use crate::storage::database;

fn validate_url(url: &str) -> Result<(), String> {
    let parsed = Url::parse(url).map_err(|_| "Invalid URL format".to_string())?;
    match parsed.scheme() {
        "http" | "https" => Ok(()),
        _ => Err("Only HTTP and HTTPS URLs are allowed".to_string()),
    }
}

// --- Sidebar data ---

#[derive(Serialize)]
pub struct SidebarFeed {
    pub id: i64,
    pub title: String,
    pub unread_count: i32,
}

#[derive(Serialize)]
pub struct SidebarSource {
    pub id: i64,
    pub name: String,
    pub source_type: SourceType,
    pub feeds: Vec<SidebarFeed>,
}

#[derive(Serialize)]
pub struct SidebarData {
    pub total_unread: i32,
    pub sources: Vec<SidebarSource>,
}

#[tauri::command]
pub fn get_sidebar_data() -> Result<SidebarData, String> {
    let total_unread = database::get_total_unread_count().map_err(|e| e.to_string())?;
    let sources = database::get_all_sources().map_err(|e| e.to_string())?;

    let mut sidebar_sources = Vec::new();
    for source in &sources {
        let feeds = database::get_feeds_for_source(source.id).map_err(|e| e.to_string())?;
        let sidebar_feeds: Vec<SidebarFeed> = feeds
            .iter()
            .map(|f| {
                let unread = database::get_unread_count_for_feed(f.id).unwrap_or(0);
                SidebarFeed {
                    id: f.id,
                    title: f.title.clone(),
                    unread_count: unread,
                }
            })
            .collect();

        sidebar_sources.push(SidebarSource {
            id: source.id,
            name: source.name.clone(),
            source_type: source.source_type.clone(),
            feeds: sidebar_feeds,
        });
    }

    Ok(SidebarData {
        total_unread,
        sources: sidebar_sources,
    })
}

// --- Sources ---

#[tauri::command]
pub fn get_all_sources() -> Result<Vec<Source>, String> {
    database::get_all_sources().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_source(source_id: i64) -> Result<(), String> {
    database::delete_source(source_id).map_err(|e| e.to_string())
}

// --- Feeds ---

#[tauri::command]
pub fn get_all_feeds() -> Result<Vec<Feed>, String> {
    database::get_all_feeds().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_feeds_for_source(source_id: i64) -> Result<Vec<Feed>, String> {
    database::get_feeds_for_source(source_id).map_err(|e| e.to_string())
}

// --- Articles ---

#[tauri::command]
pub fn get_all_articles() -> Result<Vec<Article>, String> {
    database::get_all_articles().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_articles_for_feed(feed_id: i64) -> Result<Vec<Article>, String> {
    database::get_articles_for_feed(feed_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn search_articles(feed_id: Option<i64>, query: String) -> Result<Vec<Article>, String> {
    database::search_articles(feed_id, &query).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn mark_article_read(article_id: i64) -> Result<(), String> {
    database::mark_article_read(article_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn mark_article_saved(article_id: i64, saved: bool) -> Result<(), String> {
    database::mark_article_saved(article_id, saved).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn mark_all_articles_read_for_feed(feed_id: i64) -> Result<(), String> {
    database::mark_all_articles_read_for_feed(feed_id).map_err(|e| e.to_string())?;
    Ok(())
}

// --- Add feed / Connect server ---

#[tauri::command]
pub async fn add_feed_by_url(url: String) -> Result<(), String> {
    validate_url(&url)?;
    tokio::task::spawn_blocking(move || {
        let fetched = fetcher::fetch_feed(&url)?;
        let source_id = database::insert_source(
            &fetched.title,
            &SourceType::Url,
            &url,
            None,
        )
        .map_err(|e| format!("Database error: {e}"))?;

        let feed_id = database::insert_feed(
            source_id,
            &fetched.title,
            &url,
            fetched.site_url.as_deref(),
            None,
        )
        .map_err(|e| format!("Database error: {e}"))?;

        for mut article in fetched.articles {
            article.feed_id = feed_id;
            let _ = database::insert_article(&article);
        }

        let _ = database::update_feed_last_fetched(feed_id);
        Ok(())
    })
    .await
    .map_err(|e| format!("Task error: {e}"))?
}

#[tauri::command]
pub async fn connect_greader_server(
    server_url: String,
    username: String,
    password: String,
) -> Result<(), String> {
    validate_url(&server_url)?;
    tokio::task::spawn_blocking(move || {
        let (api_base, token) = greader::authenticate(&server_url, &username, &password)?;

        let creds = ServerCredentials {
            username,
            password,
            auth_token: Some(token.clone()),
            api_key: None,
        };

        let source_name = format!("GReader: {}", server_url);
        let source_id = database::insert_source(
            &source_name,
            &SourceType::GReader,
            &api_base,
            Some(&creds),
        )
        .map_err(|e| format!("DB error: {e}"))?;

        let subscriptions = greader::fetch_subscriptions(&api_base, &token)?;

        for sub in &subscriptions {
            let feed_id = database::insert_feed(
                source_id,
                &sub.title,
                &sub.feed_url,
                sub.site_url.as_deref(),
                sub.remote_id.as_deref(),
            )
            .map_err(|e| format!("DB error: {e}"))?;

            if let Some(ref remote_id) = sub.remote_id {
                match greader::fetch_stream_contents(&api_base, &token, remote_id, 50) {
                    Ok(items) => {
                        for mut article in items {
                            article.feed_id = feed_id;
                            let _ = database::insert_article(&article);
                        }
                        let _ = database::update_feed_last_fetched(feed_id);
                    }
                    Err(e) => log::warn!("Failed to fetch articles for {}: {e}", sub.title),
                }
            }
        }

        Ok(())
    })
    .await
    .map_err(|e| format!("Task error: {e}"))?
}

#[tauri::command]
pub async fn connect_fever_server(
    server_url: String,
    username: String,
    password: String,
) -> Result<(), String> {
    validate_url(&server_url)?;
    tokio::task::spawn_blocking(move || {
        let api_key = fever::compute_api_key(&username, &password);

        if !fever::verify_auth(&server_url, &api_key)? {
            return Err("Authentication failed. Check your credentials.".to_string());
        }

        let creds = ServerCredentials {
            username,
            password,
            auth_token: None,
            api_key: Some(api_key.clone()),
        };

        let source_name = format!("Fever: {}", server_url);
        let source_id = database::insert_source(
            &source_name,
            &SourceType::Fever,
            &server_url,
            Some(&creds),
        )
        .map_err(|e| format!("DB error: {e}"))?;

        let feeds = fever::fetch_feeds(&server_url, &api_key)?;
        let mut feed_map = std::collections::HashMap::new();

        for feed in &feeds {
            let feed_id = database::insert_feed(
                source_id,
                &feed.title,
                &feed.feed_url,
                feed.site_url.as_deref(),
                feed.remote_id.as_deref(),
            )
            .map_err(|e| format!("DB error: {e}"))?;

            if let Some(ref remote_id) = feed.remote_id {
                if let Ok(rid) = remote_id.parse::<i64>() {
                    feed_map.insert(rid, feed_id);
                }
            }
        }

        match fever::fetch_items(&server_url, &api_key, None) {
            Ok(items) => {
                for mut article in items {
                    if let Some(&db_feed_id) = feed_map.get(&article.feed_id) {
                        article.feed_id = db_feed_id;
                        let _ = database::insert_article(&article);
                    }
                }
                for &feed_id in feed_map.values() {
                    let _ = database::update_feed_last_fetched(feed_id);
                }
            }
            Err(e) => log::warn!("Failed to fetch Fever items: {e}"),
        }

        Ok(())
    })
    .await
    .map_err(|e| format!("Task error: {e}"))?
}

// --- Edit connections ---

#[tauri::command]
pub async fn edit_greader_connection(
    source_id: i64,
    server_url: String,
    username: String,
    password: String,
) -> Result<(), String> {
    validate_url(&server_url)?;
    tokio::task::spawn_blocking(move || {
        let (_api_base, token) = greader::authenticate(&server_url, &username, &password)?;
        let creds = ServerCredentials {
            username,
            password,
            auth_token: Some(token),
            api_key: None,
        };
        database::update_source_credentials(source_id, &creds)
            .map_err(|e| format!("DB error: {e}"))
    })
    .await
    .map_err(|e| format!("Task error: {e}"))?
}

#[tauri::command]
pub async fn edit_fever_connection(
    source_id: i64,
    server_url: String,
    username: String,
    password: String,
) -> Result<(), String> {
    validate_url(&server_url)?;
    tokio::task::spawn_blocking(move || {
        let api_key = fever::compute_api_key(&username, &password);
        match fever::verify_auth(&server_url, &api_key) {
            Ok(true) => {
                let creds = ServerCredentials {
                    username,
                    password,
                    auth_token: None,
                    api_key: Some(api_key),
                };
                database::update_source_credentials(source_id, &creds)
                    .map_err(|e| format!("DB error: {e}"))
            }
            Ok(false) => Err("Authentication failed. Check your credentials.".to_string()),
            Err(e) => Err(e),
        }
    })
    .await
    .map_err(|e| format!("Task error: {e}"))?
}

// --- Refresh ---

#[tauri::command]
pub async fn refresh_all_feeds(app_handle: tauri::AppHandle) -> Result<(), String> {
    tokio::task::spawn_blocking(move || {
        do_refresh_all_feeds();
        let _ = app_handle.emit("feeds-refreshed", ());
    })
    .await
    .map_err(|e| format!("Task error: {e}"))?;
    Ok(())
}

pub fn do_refresh_all_feeds() {
    let sources = database::get_all_sources().unwrap_or_default();
    let max_articles = database::get_max_articles_per_feed();

    for source in &sources {
        match source.source_type {
            SourceType::Url => {
                let feeds = database::get_feeds_for_source(source.id).unwrap_or_default();
                for feed in &feeds {
                    match fetcher::fetch_feed(&feed.feed_url) {
                        Ok(fetched) => {
                            for mut article in fetched.articles {
                                article.feed_id = feed.id;
                                let _ = database::insert_article(&article);
                            }
                            let _ = database::update_feed_last_fetched(feed.id);
                            let _ = database::prune_articles_for_feed(feed.id, max_articles);
                        }
                        Err(e) => log::error!("Failed to refresh feed {}: {e}", feed.feed_url),
                    }
                }
            }
            SourceType::GReader => {
                if let Some(ref creds) = source.credentials {
                    if let Some(ref token) = creds.auth_token {
                        let feeds =
                            database::get_feeds_for_source(source.id).unwrap_or_default();
                        for feed in &feeds {
                            if let Some(ref remote_id) = feed.remote_id {
                                match greader::fetch_stream_contents(
                                    &source.url,
                                    token,
                                    remote_id,
                                    50,
                                ) {
                                    Ok(items) => {
                                        for mut article in items {
                                            article.feed_id = feed.id;
                                            let _ = database::insert_article(&article);
                                        }
                                        let _ = database::update_feed_last_fetched(feed.id);
                                        let _ = database::prune_articles_for_feed(feed.id, max_articles);
                                    }
                                    Err(e) => log::error!(
                                        "Failed to refresh GReader feed {}: {e}",
                                        feed.title
                                    ),
                                }
                            }
                        }
                    }
                }
            }
            SourceType::Fever => {
                if let Some(ref creds) = source.credentials {
                    if let Some(ref api_key) = creds.api_key {
                        match fever::fetch_items(&source.url, api_key, None) {
                            Ok(items) => {
                                let feeds =
                                    database::get_feeds_for_source(source.id).unwrap_or_default();
                                for mut article in items {
                                    if let Some(feed) = feeds.iter().find(|f| {
                                        f.remote_id.as_ref().and_then(|r| r.parse::<i64>().ok())
                                            == Some(article.feed_id)
                                    }) {
                                        article.feed_id = feed.id;
                                        let _ = database::insert_article(&article);
                                    }
                                }
                                for feed in &feeds {
                                    let _ = database::update_feed_last_fetched(feed.id);
                                    let _ = database::prune_articles_for_feed(feed.id, max_articles);
                                }
                            }
                            Err(e) => log::error!("Failed to refresh Fever feeds: {e}"),
                        }
                    }
                }
            }
        }
    }
}

// --- Settings ---

#[derive(serde::Serialize, serde::Deserialize)]
pub struct AppSettings {
    pub refresh_interval_minutes: u32,
    pub max_articles_per_feed: i64,
    pub notifications_enabled: bool,
}

#[tauri::command]
pub fn get_settings() -> AppSettings {
    AppSettings {
        refresh_interval_minutes: database::get_refresh_interval_minutes(),
        max_articles_per_feed: database::get_max_articles_per_feed(),
        notifications_enabled: database::get_notifications_enabled(),
    }
}

#[tauri::command]
pub fn update_settings(settings: AppSettings) -> Result<(), String> {
    database::set_setting("refresh_interval_minutes", &settings.refresh_interval_minutes.to_string())
        .map_err(|e| e.to_string())?;
    database::set_setting("max_articles_per_feed", &settings.max_articles_per_feed.to_string())
        .map_err(|e| e.to_string())?;
    database::set_setting(
        "notifications_enabled",
        if settings.notifications_enabled { "true" } else { "false" },
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

// --- Utility ---

#[tauri::command]
pub fn open_in_browser(url: String) -> Result<(), String> {
    validate_url(&url)?;
    webbrowser::open(&url).map_err(|e| format!("Failed to open browser: {e}"))
}

#[tauri::command]
pub fn get_total_unread_count() -> Result<i32, String> {
    database::get_total_unread_count().map_err(|e| e.to_string())
}

// --- Source details (for edit dialog) ---

#[derive(Serialize)]
pub struct SourceDetail {
    pub id: i64,
    pub name: String,
    pub source_type: SourceType,
    pub url: String,
    pub username: String,
    pub has_password: bool,
}

#[tauri::command]
pub fn get_source_detail(source_id: i64) -> Result<SourceDetail, String> {
    let sources = database::get_all_sources().map_err(|e| e.to_string())?;
    let source = sources
        .into_iter()
        .find(|s| s.id == source_id)
        .ok_or_else(|| "Source not found".to_string())?;

    let (username, has_password) = source
        .credentials
        .as_ref()
        .map(|c| (c.username.clone(), !c.password.is_empty()))
        .unwrap_or_default();

    Ok(SourceDetail {
        id: source.id,
        name: source.name,
        source_type: source.source_type,
        url: source.url,
        username,
        has_password,
    })
}
