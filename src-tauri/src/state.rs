use std::sync::Mutex;
use tauri::Emitter;
use tauri_plugin_notification::NotificationExt;

use crate::commands::do_refresh_all_feeds;
use crate::storage::database;

pub struct AutoRefreshState {
    cancel_tx: Mutex<Option<tokio::sync::oneshot::Sender<()>>>,
}

impl AutoRefreshState {
    pub fn new() -> Self {
        Self {
            cancel_tx: Mutex::new(None),
        }
    }

    pub fn start(&self, app_handle: tauri::AppHandle) {
        // Cancel previous timer if any
        if let Some(tx) = self.cancel_tx.lock().unwrap().take() {
            let _ = tx.send(());
        }

        let interval_secs = database::get_refresh_interval_minutes() as u64 * 60;
        let (tx, mut rx) = tokio::sync::oneshot::channel::<()>();
        *self.cancel_tx.lock().unwrap() = Some(tx);

        let app = app_handle.clone();
        tauri::async_runtime::spawn(async move {
            loop {
                tokio::select! {
                    _ = tokio::time::sleep(std::time::Duration::from_secs(interval_secs)) => {
                        let app = app.clone();
                        let pre_count = database::get_article_count().unwrap_or(0);

                        let _ = tokio::task::spawn_blocking(move || {
                            do_refresh_all_feeds();

                            let _ = app.emit("feeds-refreshed", ());

                            if database::get_notifications_enabled() {
                                let post_count = database::get_article_count().unwrap_or(pre_count);
                                if post_count > pre_count {
                                    let new_count = post_count - pre_count;
                                    let body = if new_count == 1 {
                                        "1 new article".to_string()
                                    } else {
                                        format!("{new_count} new articles")
                                    };
                                    let _ = app.notification()
                                        .builder()
                                        .title("RustyRSS")
                                        .body(&body)
                                        .show();
                                    let _ = app.emit("new-articles", body);
                                }
                            }
                        }).await;
                    }
                    _ = &mut rx => {
                        break;
                    }
                }
            }
        });
    }
}

#[tauri::command]
pub fn restart_auto_refresh(
    app_handle: tauri::AppHandle,
    state: tauri::State<'_, AutoRefreshState>,
) {
    state.start(app_handle);
}
