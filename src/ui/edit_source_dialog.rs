use adw::prelude::*;

use crate::feed::{fever, greader};
use crate::models::source::{ServerCredentials, SourceType};
use crate::storage::database;

pub fn show_edit_source_dialog<F: Fn() + Clone + 'static>(
    window: &adw::ApplicationWindow,
    source_id: i64,
    on_done: F,
) {
    let sources = database::get_all_sources().unwrap_or_default();
    let Some(source) = sources.into_iter().find(|s| s.id == source_id) else {
        return;
    };

    let dialog = adw::Dialog::builder()
        .title("Edit Connection")
        .content_width(450)
        .content_height(350)
        .build();

    let toolbar_view = adw::ToolbarView::new();
    let header = adw::HeaderBar::new();
    toolbar_view.add_top_bar(&header);

    let page = gtk::Box::new(gtk::Orientation::Vertical, 12);
    page.set_margin_start(24);
    page.set_margin_end(24);
    page.set_margin_top(24);
    page.set_margin_bottom(24);

    let type_label = match source.source_type {
        SourceType::GReader => "GReader (FreshRSS)",
        SourceType::Fever => "Fever API",
        SourceType::Url => "Direct URL",
    };

    let desc = gtk::Label::new(Some(&format!("Edit {} connection settings:", type_label)));
    desc.set_halign(gtk::Align::Start);
    desc.set_wrap(true);
    page.append(&desc);

    let creds = source.credentials.as_ref();

    let server_entry = adw::EntryRow::builder()
        .title("Server URL")
        .text(&source.url)
        .build();

    let username_entry = adw::EntryRow::builder()
        .title("Username")
        .text(creds.map(|c| c.username.as_str()).unwrap_or(""))
        .build();

    let password_entry = adw::PasswordEntryRow::builder()
        .title("Password / API Key")
        .text(creds.map(|c| c.password.as_str()).unwrap_or(""))
        .build();

    let group = adw::PreferencesGroup::new();
    group.add(&server_entry);
    group.add(&username_entry);
    group.add(&password_entry);
    page.append(&group);

    let status_label = gtk::Label::new(None);
    status_label.set_halign(gtk::Align::Start);
    status_label.set_wrap(true);
    status_label.add_css_class("dim-label");
    page.append(&status_label);

    let save_button = gtk::Button::builder()
        .label("Save & Reconnect")
        .halign(gtk::Align::End)
        .build();
    save_button.add_css_class("suggested-action");
    page.append(&save_button);

    let source_type = source.source_type.clone();
    let dialog_ref = dialog.clone();
    save_button.connect_clicked(move |btn| {
        let server_url = server_entry.text().to_string();
        let username = username_entry.text().to_string();
        let password = password_entry.text().to_string();

        if server_url.is_empty() || username.is_empty() || password.is_empty() {
            status_label.set_label("Please fill in all fields.");
            return;
        }

        btn.set_sensitive(false);
        status_label.set_label("Reconnecting...");

        let on_done = on_done.clone();
        let dialog_ref = dialog_ref.clone();
        let status_label = status_label.clone();
        let btn = btn.clone();
        let source_type = source_type.clone();

        let (sender, receiver) = async_channel::bounded::<Result<(), String>>(1);

        std::thread::spawn(move || {
            let result = match source_type {
                SourceType::GReader => {
                    match greader::authenticate(&server_url, &username, &password) {
                        Ok((_api_base, token)) => {
                            let creds = ServerCredentials {
                                username,
                                password,
                                auth_token: Some(token),
                                api_key: None,
                            };
                            database::update_source_credentials(source_id, &creds)
                                .map_err(|e| format!("DB error: {e}"))
                        }
                        Err(e) => Err(e),
                    }
                }
                SourceType::Fever => {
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
                }
                SourceType::Url => Ok(()),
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

    toolbar_view.set_content(Some(&page));
    dialog.set_child(Some(&toolbar_view));
    dialog.present(Some(window));
}
