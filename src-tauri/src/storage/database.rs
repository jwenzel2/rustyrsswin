use rusqlite::{params, Connection, Result};
use std::path::PathBuf;
use std::sync::Mutex;

use crate::models::{Article, Feed, Source, SourceType};
use crate::models::source::ServerCredentials;

static DB: std::sync::OnceLock<Mutex<Connection>> = std::sync::OnceLock::new();

fn db_path() -> PathBuf {
    let data_dir = dirs::data_dir()
        .expect("Failed to find data directory")
        .join("rustyrss");
    std::fs::create_dir_all(&data_dir).expect("Failed to create data directory");
    data_dir.join("rustyrss.db")
}

pub fn init_db() -> Result<()> {
    let conn = Connection::open(db_path())?;
    conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON;")?;

    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS sources (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL,
            source_type TEXT NOT NULL CHECK(source_type IN ('url', 'greader', 'fever')),
            url TEXT NOT NULL,
            credentials TEXT,
            created_at TEXT NOT NULL DEFAULT (datetime('now'))
        );

        CREATE TABLE IF NOT EXISTS feeds (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            source_id INTEGER NOT NULL REFERENCES sources(id) ON DELETE CASCADE,
            title TEXT NOT NULL,
            feed_url TEXT NOT NULL,
            site_url TEXT,
            remote_id TEXT,
            last_fetched TEXT,
            UNIQUE(source_id, feed_url)
        );

        CREATE TABLE IF NOT EXISTS articles (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            feed_id INTEGER NOT NULL REFERENCES feeds(id) ON DELETE CASCADE,
            remote_id TEXT,
            title TEXT NOT NULL,
            author TEXT,
            summary TEXT,
            content TEXT,
            url TEXT,
            published TEXT,
            is_read INTEGER NOT NULL DEFAULT 0,
            is_saved INTEGER NOT NULL DEFAULT 0,
            UNIQUE(feed_id, url)
        );

        CREATE TABLE IF NOT EXISTS settings (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );"
    )?;

    DB.set(Mutex::new(conn))
        .map_err(|_| rusqlite::Error::InvalidParameterName("DB already initialized".into()))?;
    Ok(())
}

fn with_db<F, T>(f: F) -> Result<T>
where
    F: FnOnce(&Connection) -> Result<T>,
{
    let conn = DB
        .get()
        .expect("Database not initialized")
        .lock()
        .expect("Database lock poisoned");
    f(&conn)
}

// --- Source CRUD ---

pub fn insert_source(name: &str, source_type: &SourceType, url: &str, credentials: Option<&ServerCredentials>) -> Result<i64> {
    with_db(|conn| {
        let creds_json = match credentials {
            Some(c) => Some(serde_json::to_string(c).map_err(|e| {
                rusqlite::Error::ToSqlConversionFailure(Box::new(e))
            })?),
            None => None,
        };
        conn.execute(
            "INSERT INTO sources (name, source_type, url, credentials) VALUES (?1, ?2, ?3, ?4)",
            params![name, source_type.as_str(), url, creds_json],
        )?;
        Ok(conn.last_insert_rowid())
    })
}

pub fn get_all_sources() -> Result<Vec<Source>> {
    with_db(|conn| {
        let mut stmt = conn.prepare("SELECT id, name, source_type, url, credentials, created_at FROM sources")?;
        let sources = stmt
            .query_map([], |row| {
                let st: String = row.get(2)?;
                let creds: Option<String> = row.get(4)?;
                Ok(Source {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    source_type: SourceType::from_str(&st).unwrap_or(SourceType::Url),
                    url: row.get(3)?,
                    credentials: creds.and_then(|c| serde_json::from_str(&c).ok()),
                    created_at: row.get(5)?,
                })
            })?
            .collect::<Result<Vec<_>>>()?;
        Ok(sources)
    })
}

pub fn update_source_credentials(source_id: i64, credentials: &ServerCredentials) -> Result<()> {
    with_db(|conn| {
        let creds_json = serde_json::to_string(credentials).map_err(|e| {
            rusqlite::Error::ToSqlConversionFailure(Box::new(e))
        })?;
        conn.execute(
            "UPDATE sources SET credentials = ?1 WHERE id = ?2",
            params![creds_json, source_id],
        )?;
        Ok(())
    })
}

pub fn delete_source(source_id: i64) -> Result<()> {
    with_db(|conn| {
        conn.execute("DELETE FROM sources WHERE id = ?1", params![source_id])?;
        Ok(())
    })
}

// --- Feed CRUD ---

pub fn insert_feed(source_id: i64, title: &str, feed_url: &str, site_url: Option<&str>, remote_id: Option<&str>) -> Result<i64> {
    with_db(|conn| {
        conn.execute(
            "INSERT OR IGNORE INTO feeds (source_id, title, feed_url, site_url, remote_id) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![source_id, title, feed_url, site_url, remote_id],
        )?;
        let id = conn.query_row(
            "SELECT id FROM feeds WHERE source_id = ?1 AND feed_url = ?2",
            params![source_id, feed_url],
            |row| row.get(0),
        )?;
        Ok(id)
    })
}

pub fn get_feeds_for_source(source_id: i64) -> Result<Vec<Feed>> {
    with_db(|conn| {
        let mut stmt = conn.prepare(
            "SELECT id, source_id, title, feed_url, site_url, remote_id, last_fetched FROM feeds WHERE source_id = ?1 ORDER BY title"
        )?;
        let feeds = stmt
            .query_map(params![source_id], |row| {
                Ok(Feed {
                    id: row.get(0)?,
                    source_id: row.get(1)?,
                    title: row.get(2)?,
                    feed_url: row.get(3)?,
                    site_url: row.get(4)?,
                    remote_id: row.get(5)?,
                    last_fetched: row.get(6)?,
                })
            })?
            .collect::<Result<Vec<_>>>()?;
        Ok(feeds)
    })
}

pub fn get_all_feeds() -> Result<Vec<Feed>> {
    with_db(|conn| {
        let mut stmt = conn.prepare(
            "SELECT id, source_id, title, feed_url, site_url, remote_id, last_fetched FROM feeds ORDER BY title"
        )?;
        let feeds = stmt
            .query_map([], |row| {
                Ok(Feed {
                    id: row.get(0)?,
                    source_id: row.get(1)?,
                    title: row.get(2)?,
                    feed_url: row.get(3)?,
                    site_url: row.get(4)?,
                    remote_id: row.get(5)?,
                    last_fetched: row.get(6)?,
                })
            })?
            .collect::<Result<Vec<_>>>()?;
        Ok(feeds)
    })
}

pub fn update_feed_last_fetched(feed_id: i64) -> Result<()> {
    with_db(|conn| {
        conn.execute(
            "UPDATE feeds SET last_fetched = datetime('now') WHERE id = ?1",
            params![feed_id],
        )?;
        Ok(())
    })
}

// --- Article CRUD ---

pub fn insert_article(article: &Article) -> Result<i64> {
    with_db(|conn| {
        conn.execute(
            "INSERT OR IGNORE INTO articles (feed_id, remote_id, title, author, summary, content, url, published, is_read, is_saved)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                article.feed_id,
                article.remote_id,
                article.title,
                article.author,
                article.summary,
                article.content,
                article.url,
                article.published,
                article.is_read as i32,
                article.is_saved as i32,
            ],
        )?;
        Ok(conn.last_insert_rowid())
    })
}

pub fn get_articles_for_feed(feed_id: i64) -> Result<Vec<Article>> {
    with_db(|conn| {
        let mut stmt = conn.prepare(
            "SELECT a.id, a.feed_id, a.remote_id, a.title, a.author, a.summary, a.content, a.url, a.published, a.is_read, a.is_saved, f.title
             FROM articles a JOIN feeds f ON a.feed_id = f.id
             WHERE a.feed_id = ?1
             ORDER BY a.published DESC, a.id DESC"
        )?;
        let articles = stmt
            .query_map(params![feed_id], map_article_row)?
            .collect::<Result<Vec<_>>>()?;
        Ok(articles)
    })
}

pub fn get_all_articles() -> Result<Vec<Article>> {
    with_db(|conn| {
        let mut stmt = conn.prepare(
            "SELECT a.id, a.feed_id, a.remote_id, a.title, a.author, a.summary, a.content, a.url, a.published, a.is_read, a.is_saved, f.title
             FROM articles a JOIN feeds f ON a.feed_id = f.id
             ORDER BY a.published DESC, a.id DESC"
        )?;
        let articles = stmt
            .query_map([], map_article_row)?
            .collect::<Result<Vec<_>>>()?;
        Ok(articles)
    })
}

pub fn search_articles(feed_id: Option<i64>, query: &str) -> Result<Vec<Article>> {
    let pattern = format!("%{}%", query.to_lowercase());
    with_db(|conn| {
        let articles = if let Some(feed_id) = feed_id {
            let mut stmt = conn.prepare(
                "SELECT a.id, a.feed_id, a.remote_id, a.title, a.author, a.summary, a.content, a.url, a.published, a.is_read, a.is_saved, f.title
                 FROM articles a JOIN feeds f ON a.feed_id = f.id
                 WHERE a.feed_id = ?1
                   AND (
                        lower(a.title) LIKE ?2
                     OR lower(a.summary) LIKE ?2
                     OR lower(a.content) LIKE ?2
                   )
                 ORDER BY a.published DESC, a.id DESC"
            )?;
            let rows = stmt.query_map(params![feed_id, pattern], map_article_row)?;
            rows.collect::<Result<Vec<_>>>()?
        } else {
            let mut stmt = conn.prepare(
                "SELECT a.id, a.feed_id, a.remote_id, a.title, a.author, a.summary, a.content, a.url, a.published, a.is_read, a.is_saved, f.title
                 FROM articles a JOIN feeds f ON a.feed_id = f.id
                 WHERE (
                        lower(a.title) LIKE ?1
                     OR lower(a.summary) LIKE ?1
                     OR lower(a.content) LIKE ?1
                   )
                 ORDER BY a.published DESC, a.id DESC"
            )?;
            let rows = stmt.query_map(params![pattern], map_article_row)?;
            rows.collect::<Result<Vec<_>>>()?
        };
        Ok(articles)
    })
}

pub fn mark_article_read(article_id: i64) -> Result<()> {
    with_db(|conn| {
        conn.execute(
            "UPDATE articles SET is_read = 1 WHERE id = ?1",
            params![article_id],
        )?;
        Ok(())
    })
}

pub fn mark_article_saved(article_id: i64, saved: bool) -> Result<()> {
    with_db(|conn| {
        conn.execute(
            "UPDATE articles SET is_saved = ?1 WHERE id = ?2",
            params![saved as i32, article_id],
        )?;
        Ok(())
    })
}

pub fn get_unread_count_for_feed(feed_id: i64) -> Result<i32> {
    with_db(|conn| {
        conn.query_row(
            "SELECT COUNT(*) FROM articles WHERE feed_id = ?1 AND is_read = 0",
            params![feed_id],
            |row| row.get(0),
        )
    })
}

pub fn get_total_unread_count() -> Result<i32> {
    with_db(|conn| {
        conn.query_row(
            "SELECT COUNT(*) FROM articles WHERE is_read = 0",
            [],
            |row| row.get(0),
        )
    })
}

pub fn get_article_count() -> Result<i64> {
    with_db(|conn| conn.query_row("SELECT COUNT(*) FROM articles", [], |row| row.get(0)))
}

// --- Settings ---

pub fn get_setting(key: &str) -> Result<Option<String>> {
    with_db(|conn| {
        let mut stmt = conn.prepare("SELECT value FROM settings WHERE key = ?1")?;
        let mut rows = stmt.query(params![key])?;
        if let Some(row) = rows.next()? {
            Ok(Some(row.get(0)?))
        } else {
            Ok(None)
        }
    })
}

pub fn set_setting(key: &str, value: &str) -> Result<()> {
    with_db(|conn| {
        conn.execute(
            "INSERT OR REPLACE INTO settings (key, value) VALUES (?1, ?2)",
            params![key, value],
        )?;
        Ok(())
    })
}

pub fn get_refresh_interval_minutes() -> u32 {
    get_setting("refresh_interval_minutes")
        .ok()
        .flatten()
        .and_then(|v| v.parse().ok())
        .unwrap_or(15)
}

pub fn get_max_articles_per_feed() -> i64 {
    get_setting("max_articles_per_feed")
        .ok()
        .flatten()
        .and_then(|v| v.parse().ok())
        .unwrap_or(250)
}

pub fn get_notifications_enabled() -> bool {
    get_setting("notifications_enabled")
        .ok()
        .flatten()
        .map(|v| v == "true")
        .unwrap_or(true)
}

pub fn mark_all_articles_read_for_feed(feed_id: i64) -> Result<usize> {
    with_db(|conn| {
        let changed = conn.execute(
            "UPDATE articles SET is_read = 1 WHERE feed_id = ?1 AND is_read = 0",
            params![feed_id],
        )?;
        Ok(changed)
    })
}

pub fn prune_articles_for_feed(feed_id: i64, max_articles: i64) -> Result<usize> {
    with_db(|conn| {
        let changed = conn.execute(
            "DELETE FROM articles WHERE id IN (
                SELECT id FROM articles WHERE feed_id = ?1
                ORDER BY published DESC, id DESC
                LIMIT -1 OFFSET ?2
            )",
            params![feed_id, max_articles],
        )?;
        Ok(changed)
    })
}

fn map_article_row(row: &rusqlite::Row) -> rusqlite::Result<Article> {
    let is_read: i32 = row.get(9)?;
    let is_saved: i32 = row.get(10)?;
    Ok(Article {
        id: row.get(0)?,
        feed_id: row.get(1)?,
        remote_id: row.get(2)?,
        title: row.get(3)?,
        author: row.get(4)?,
        summary: row.get(5)?,
        content: row.get(6)?,
        url: row.get(7)?,
        published: row.get(8)?,
        is_read: is_read != 0,
        is_saved: is_saved != 0,
        feed_title: row.get(11)?,
    })
}
