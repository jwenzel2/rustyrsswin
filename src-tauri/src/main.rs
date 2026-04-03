#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod feed;
mod models;
mod state;
mod storage;

use tauri::{Emitter, Manager};

use storage::database;

fn main() {
    env_logger::init();

    database::init_db().expect("Failed to initialize database");

    let auto_refresh = state::AutoRefreshState::new();

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_notification::init())
        .manage(auto_refresh)
        .invoke_handler(tauri::generate_handler![
            commands::get_sidebar_data,
            commands::get_all_sources,
            commands::delete_source,
            commands::get_all_feeds,
            commands::get_feeds_for_source,
            commands::get_all_articles,
            commands::get_articles_for_feed,
            commands::search_articles,
            commands::mark_article_read,
            commands::mark_article_saved,
            commands::mark_all_articles_read_for_feed,
            commands::add_feed_by_url,
            commands::connect_greader_server,
            commands::connect_fever_server,
            commands::edit_greader_connection,
            commands::edit_fever_connection,
            commands::refresh_all_feeds,
            commands::get_settings,
            commands::update_settings,
            commands::open_in_browser,
            commands::get_total_unread_count,
            commands::get_source_detail,
            state::restart_auto_refresh,
        ])
        .setup(|app| {
            // Start auto-refresh and initial feed refresh
            let handle = app.handle().clone();
            let state = app.state::<state::AutoRefreshState>();
            state.start(handle.clone());

            // Refresh all feeds on startup
            tauri::async_runtime::spawn(async move {
                let _ = tokio::task::spawn_blocking(move || {
                    commands::do_refresh_all_feeds();
                    let _ = handle.emit("feeds-refreshed", ());
                })
                .await;
            });

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
