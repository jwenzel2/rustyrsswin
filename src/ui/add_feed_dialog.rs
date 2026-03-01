use adw::prelude::*;

use crate::feed::{fetcher, fever, greader};
use crate::models::source::{ServerCredentials, SourceType};
use crate::storage::database;

pub fn show_add_feed_dialog<F: Fn() + Clone + 'static>(
    window: &adw::ApplicationWindow,
    on_done: F,
) {
    let dialog = adw::Dialog::builder()
        .title("Add Feed")
        .content_width(450)
        .content_height(400)
        .build();

    let toolbar_view = adw::ToolbarView::new();

    let header = adw::HeaderBar::new();
    toolbar_view.add_top_bar(&header);

    let stack = adw::ViewStack::new();

    let url_page = build_url_page(&dialog, on_done.clone());
    stack.add_titled(&url_page, Some("url"), "Feed URL");

    let server_page = build_server_page(&dialog, on_done);
    stack.add_titled(&server_page, Some("server"), "Server");

    let switcher = adw::ViewSwitcher::builder()
        .stack(&stack)
        .policy(adw::ViewSwitcherPolicy::Wide)
        .build();
    header.set_title_widget(Some(&switcher));

    toolbar_view.set_content(Some(&stack));
    dialog.set_child(Some(&toolbar_view));
    dialog.present(Some(window));
}

fn build_url_page<F: Fn() + Clone + 'static>(dialog: &adw::Dialog, on_done: F) -> gtk::Box {
    let page = gtk::Box::new(gtk::Orientation::Vertical, 12);
    page.set_margin_start(24);
    page.set_margin_end(24);
    page.set_margin_top(24);
    page.set_margin_bottom(24);

    let description = gtk::Label::new(Some("Enter the URL of an RSS or Atom feed:"));
    description.set_halign(gtk::Align::Start);
    description.set_wrap(true);
    page.append(&description);

    let url_entry = adw::EntryRow::builder().title("Feed URL").build();
    let url_group = adw::PreferencesGroup::new();
    url_group.add(&url_entry);
    page.append(&url_group);

    let status_label = gtk::Label::new(None);
    status_label.set_halign(gtk::Align::Start);
    status_label.set_wrap(true);
    status_label.add_css_class("dim-label");
    page.append(&status_label);

    let add_button = gtk::Button::builder()
        .label("Add Feed")
        .halign(gtk::Align::End)
        .build();
    add_button.add_css_class("suggested-action");
    page.append(&add_button);

    let dialog_ref = dialog.clone();
    add_button.connect_clicked(move |btn| {
        let url = url_entry.text().to_string();
        if url.is_empty() {
            status_label.set_label("Please enter a URL.");
            return;
        }

        btn.set_sensitive(false);
        status_label.set_label("Fetching feed...");

        let on_done = on_done.clone();
        let dialog_ref = dialog_ref.clone();
        let status_label = status_label.clone();
        let btn = btn.clone();

        // Use channel: thread does network+DB work, sends result back
        let (sender, receiver) = async_channel::bounded::<Result<(), String>>(1);

        std::thread::spawn(move || {
            let result = (|| -> Result<(), String> {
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
            })();
            let _ = sender.send_blocking(result);
        });

        glib::spawn_future_local(async move {
            if let Ok(result) = receiver.recv().await {
                match result {
                    Ok(()) => {
                        on_done();
                        dialog_ref.close();
                    }
                    Err(e) => {
                        status_label.set_label(&e);
                        btn.set_sensitive(true);
                    }
                }
            }
        });
    });

    page
}

fn build_server_page<F: Fn() + Clone + 'static>(dialog: &adw::Dialog, on_done: F) -> gtk::Box {
    let page = gtk::Box::new(gtk::Orientation::Vertical, 12);
    page.set_margin_start(24);
    page.set_margin_end(24);
    page.set_margin_top(24);
    page.set_margin_bottom(24);

    let description = gtk::Label::new(Some("Connect to a self-hosted RSS server:"));
    description.set_halign(gtk::Align::Start);
    description.set_wrap(true);
    page.append(&description);

    let type_model = gtk::StringList::new(&["GReader (FreshRSS)", "Fever"]);
    let type_row = adw::ComboRow::builder()
        .title("Server Type")
        .model(&type_model)
        .build();

    let server_entry = adw::EntryRow::builder().title("Server URL").build();

    let username_entry = adw::EntryRow::builder().title("Username").build();

    let password_entry = adw::PasswordEntryRow::builder()
        .title("Password / API Key")
        .build();

    let group = adw::PreferencesGroup::new();
    group.add(&type_row);
    group.add(&server_entry);
    group.add(&username_entry);
    group.add(&password_entry);
    page.append(&group);

    let status_label = gtk::Label::new(None);
    status_label.set_halign(gtk::Align::Start);
    status_label.set_wrap(true);
    status_label.add_css_class("dim-label");
    page.append(&status_label);

    let connect_button = gtk::Button::builder()
        .label("Connect")
        .halign(gtk::Align::End)
        .build();
    connect_button.add_css_class("suggested-action");
    page.append(&connect_button);

    let dialog_ref = dialog.clone();
    connect_button.connect_clicked(move |btn| {
        let server_type_idx = type_row.selected();
        let server_url = server_entry.text().to_string();
        let username = username_entry.text().to_string();
        let password = password_entry.text().to_string();

        if server_url.is_empty() || username.is_empty() || password.is_empty() {
            status_label.set_label("Please fill in all fields.");
            return;
        }

        btn.set_sensitive(false);
        status_label.set_label("Connecting...");

        let on_done = on_done.clone();
        let dialog_ref = dialog_ref.clone();
        let status_label = status_label.clone();
        let btn = btn.clone();

        let (sender, receiver) = async_channel::bounded::<Result<(), String>>(1);

        std::thread::spawn(move || {
            let result = if server_type_idx == 0 {
                connect_greader(&server_url, &username, &password)
            } else {
                connect_fever(&server_url, &username, &password)
            };
            let _ = sender.send_blocking(result);
        });

        glib::spawn_future_local(async move {
            if let Ok(result) = receiver.recv().await {
                match result {
                    Ok(()) => {
                        on_done();
                        dialog_ref.close();
                    }
                    Err(e) => {
                        status_label.set_label(&e);
                        btn.set_sensitive(true);
                    }
                }
            }
        });
    });

    page
}

fn connect_greader(server_url: &str, username: &str, password: &str) -> Result<(), String> {
    let (api_base, token) = greader::authenticate(server_url, username, password)?;

    let creds = ServerCredentials {
        username: username.to_string(),
        password: password.to_string(),
        auth_token: Some(token.clone()),
        api_key: None,
    };

    let source_name = format!("GReader: {}", server_url);
    // Store the resolved api_base as the source URL so refresh uses the correct path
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
}

fn connect_fever(server_url: &str, username: &str, password: &str) -> Result<(), String> {
    let api_key = fever::compute_api_key(username, password);

    if !fever::verify_auth(server_url, &api_key)? {
        return Err("Authentication failed. Check your credentials.".to_string());
    }

    let creds = ServerCredentials {
        username: username.to_string(),
        password: password.to_string(),
        auth_token: None,
        api_key: Some(api_key.clone()),
    };

    let source_name = format!("Fever: {}", server_url);
    let source_id = database::insert_source(
        &source_name,
        &SourceType::Fever,
        server_url,
        Some(&creds),
    )
    .map_err(|e| format!("DB error: {e}"))?;

    let feeds = fever::fetch_feeds(server_url, &api_key)?;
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

    match fever::fetch_items(server_url, &api_key, None) {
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
}
