use adw::prelude::*;

use crate::storage::database;

pub fn show_preferences_dialog<F: Fn() + 'static>(
    window: &adw::ApplicationWindow,
    on_settings_changed: F,
) {
    let dialog = adw::PreferencesDialog::new();
    dialog.set_title("Preferences");

    let page = adw::PreferencesPage::new();

    // --- Refresh interval ---
    let refresh_group = adw::PreferencesGroup::builder()
        .title("Refresh")
        .build();

    let interval_options = gtk::StringList::new(&["5 minutes", "10 minutes", "15 minutes", "30 minutes", "60 minutes"]);
    let interval_values: Vec<u32> = vec![5, 10, 15, 30, 60];

    let interval_row = adw::ComboRow::builder()
        .title("Auto-refresh interval")
        .model(&interval_options)
        .build();

    // Set current value
    let current_interval = database::get_refresh_interval_minutes();
    let current_idx = interval_values
        .iter()
        .position(|&v| v == current_interval)
        .unwrap_or(2); // default to 15 min
    interval_row.set_selected(current_idx as u32);

    refresh_group.add(&interval_row);
    page.add(&refresh_group);

    // --- Article retention ---
    let retention_group = adw::PreferencesGroup::builder()
        .title("Storage")
        .build();

    let current_max = database::get_max_articles_per_feed() as f64;
    let max_adj = gtk::Adjustment::new(current_max, 50.0, 2000.0, 10.0, 50.0, 0.0);

    let max_row = adw::SpinRow::builder()
        .title("Max articles per feed")
        .subtitle("Oldest articles beyond this limit are pruned on refresh")
        .adjustment(&max_adj)
        .build();

    retention_group.add(&max_row);
    page.add(&retention_group);

    // --- Notifications ---
    let notifications_group = adw::PreferencesGroup::builder()
        .title("Notifications")
        .build();

    let notifications_row = adw::SwitchRow::builder()
        .title("New article notifications")
        .subtitle("Show a notification after auto-refresh when new articles arrive")
        .active(database::get_notifications_enabled())
        .build();

    notifications_group.add(&notifications_row);
    page.add(&notifications_group);

    dialog.add(&page);

    // Save on close
    let on_settings_changed = std::rc::Rc::new(on_settings_changed);

    {
        let on_settings_changed = on_settings_changed.clone();
        let interval_values_clone = interval_values.clone();
        interval_row.connect_selected_notify(move |row| {
            let idx = row.selected() as usize;
            if let Some(&val) = interval_values_clone.get(idx) {
                let _ = database::set_setting("refresh_interval_minutes", &val.to_string());
                on_settings_changed();
            }
        });
    }

    {
        let on_settings_changed = on_settings_changed.clone();
        max_adj.connect_value_changed(move |adj| {
            let val = adj.value() as i64;
            let _ = database::set_setting("max_articles_per_feed", &val.to_string());
            on_settings_changed();
        });
    }

    {
        let on_settings_changed = on_settings_changed.clone();
        notifications_row.connect_active_notify(move |row| {
            let _ = database::set_setting(
                "notifications_enabled",
                if row.is_active() { "true" } else { "false" },
            );
            on_settings_changed();
        });
    }

    dialog.present(Some(window));
}
