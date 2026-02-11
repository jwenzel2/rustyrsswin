use adw::prelude::*;
use std::rc::Rc;

use crate::models::SourceType;
use crate::storage::database;
use crate::ui::edit_source_dialog;

pub fn show_subscription_list<F: Fn() + Clone + 'static>(
    window: &adw::ApplicationWindow,
    on_changed: F,
) {
    let dialog = adw::Dialog::builder()
        .title("Manage Subscriptions")
        .content_width(500)
        .content_height(500)
        .build();

    let toolbar_view = adw::ToolbarView::new();
    let header = adw::HeaderBar::new();
    toolbar_view.add_top_bar(&header);

    let scrolled = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .vexpand(true)
        .build();

    let content = gtk::Box::new(gtk::Orientation::Vertical, 12);
    content.set_margin_start(24);
    content.set_margin_end(24);
    content.set_margin_top(24);
    content.set_margin_bottom(24);

    populate_subscriptions(&content, window, &on_changed, &dialog);

    scrolled.set_child(Some(&content));
    toolbar_view.set_content(Some(&scrolled));
    dialog.set_child(Some(&toolbar_view));
    dialog.present(Some(window));
}

fn populate_subscriptions<F: Fn() + Clone + 'static>(
    content: &gtk::Box,
    window: &adw::ApplicationWindow,
    on_changed: &F,
    dialog: &adw::Dialog,
) {
    let mut child = content.first_child();
    while let Some(widget) = child {
        child = widget.next_sibling();
        content.remove(&widget);
    }

    let sources = database::get_all_sources().unwrap_or_default();

    if sources.is_empty() {
        let empty_label =
            gtk::Label::new(Some("No subscriptions yet. Use the + button to add feeds."));
        empty_label.add_css_class("dim-label");
        empty_label.set_vexpand(true);
        empty_label.set_valign(gtk::Align::Center);
        content.append(&empty_label);
        return;
    }

    for source in &sources {
        let type_label = match source.source_type {
            SourceType::Url => "Direct URL",
            SourceType::GReader => "GReader (FreshRSS)",
            SourceType::Fever => "Fever API",
        };

        let group = adw::PreferencesGroup::builder()
            .title(&source.name)
            .description(type_label)
            .build();

        let feeds = database::get_feeds_for_source(source.id).unwrap_or_default();
        for feed in &feeds {
            let subtitle = if let Some(ref site_url) = feed.site_url {
                site_url.clone()
            } else {
                feed.feed_url.clone()
            };

            let row = adw::ActionRow::builder()
                .title(&feed.title)
                .subtitle(&subtitle)
                .build();
            group.add(&row);
        }

        // Action buttons row
        let actions_row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        actions_row.set_halign(gtk::Align::End);
        actions_row.set_margin_top(4);

        // Edit Connection button for server-based sources
        if source.source_type != SourceType::Url {
            let edit_btn = gtk::Button::builder()
                .label("Edit Connection")
                .build();
            edit_btn.add_css_class("flat");

            let window_ref = window.clone();
            let source_id = source.id;
            let on_changed = on_changed.clone();
            let dialog_ref = dialog.clone();
            edit_btn.connect_clicked(move |_| {
                let on_changed = on_changed.clone();
                let dialog_ref = dialog_ref.clone();
                edit_source_dialog::show_edit_source_dialog(&window_ref, source_id, move || {
                    on_changed();
                    dialog_ref.close();
                });
            });
            actions_row.append(&edit_btn);
        }

        // Remove button
        let remove_btn = gtk::Button::builder()
            .label("Remove")
            .build();
        remove_btn.add_css_class("flat");
        remove_btn.add_css_class("destructive-action");

        let on_changed = on_changed.clone();
        let dialog_ref = dialog.clone();
        let source_id = source.id;
        let source_name = source.name.clone();
        let window_ref = Rc::new(window.clone());
        let content_ref = content.clone();
        remove_btn.connect_clicked(move |_| {
            let on_changed = on_changed.clone();
            let dialog_ref = dialog_ref.clone();
            let content_ref = content_ref.clone();
            let window_ref = window_ref.clone();

            let confirm = adw::AlertDialog::builder()
                .heading("Remove Source?")
                .body(format!(
                    "This will remove \"{}\" and all its feeds and articles.",
                    source_name
                ))
                .build();
            confirm.add_response("cancel", "Cancel");
            confirm.add_response("remove", "Remove");
            confirm.set_response_appearance("remove", adw::ResponseAppearance::Destructive);

            let on_changed = on_changed.clone();
            let window_for_response = window_ref.clone();
            confirm.connect_response(None, move |_, response| {
                if response == "remove" {
                    let _ = database::delete_source(source_id);
                    on_changed();
                    populate_subscriptions(
                        &content_ref,
                        &window_for_response,
                        &on_changed,
                        &dialog_ref,
                    );
                }
            });

            confirm.present(Some(&*window_ref));
        });
        actions_row.append(&remove_btn);

        content.append(&group);
        content.append(&actions_row);
    }
}
