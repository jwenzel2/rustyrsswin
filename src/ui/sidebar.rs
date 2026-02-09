use adw::prelude::*;
use glib::subclass::prelude::*;
use std::cell::RefCell;

use crate::storage::database;

// Simple GObject to hold sidebar row data
mod imp {
    use super::*;
    use glib::Properties;

    #[derive(Default, Properties)]
    #[properties(wrapper_type = super::SidebarRow)]
    pub struct SidebarRow {
        #[property(get, set)]
        pub label: RefCell<String>,
        #[property(get, set)]
        pub feed_id: RefCell<i64>,
        #[property(get, set)]
        pub is_header: RefCell<bool>,
        #[property(get, set)]
        pub unread_count: RefCell<i32>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for SidebarRow {
        const NAME: &'static str = "RustyRssSidebarRow";
        type Type = super::SidebarRow;
    }

    #[glib::derived_properties]
    impl ObjectImpl for SidebarRow {}
}

glib::wrapper! {
    pub struct SidebarRow(ObjectSubclass<imp::SidebarRow>);
}

impl SidebarRow {
    pub fn new(label: &str, feed_id: i64, is_header: bool, unread_count: i32) -> Self {
        glib::Object::builder()
            .property("label", label)
            .property("feed-id", feed_id)
            .property("is-header", is_header)
            .property("unread-count", unread_count)
            .build()
    }
}

pub fn build_sidebar() -> (gtk::Box, gio::ListStore) {
    let model = gio::ListStore::new::<SidebarRow>();

    let factory = gtk::SignalListItemFactory::new();
    factory.connect_setup(|_, list_item| {
        let list_item = list_item.downcast_ref::<gtk::ListItem>().unwrap();
        let hbox = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        hbox.set_margin_start(8);
        hbox.set_margin_end(8);
        hbox.set_margin_top(4);
        hbox.set_margin_bottom(4);

        let label = gtk::Label::new(None);
        label.set_halign(gtk::Align::Start);
        label.set_hexpand(true);
        label.set_ellipsize(gtk::pango::EllipsizeMode::End);

        let badge = gtk::Label::new(None);
        badge.add_css_class("dim-label");
        badge.add_css_class("caption");

        hbox.append(&label);
        hbox.append(&badge);

        // Right-click gesture for context menu
        let gesture = gtk::GestureClick::new();
        gesture.set_button(3); // right click

        let list_item_weak = list_item.downgrade();
        gesture.connect_pressed(move |gesture, _n_press, x, y| {
            let Some(list_item) = list_item_weak.upgrade() else {
                return;
            };
            let Some(row) = list_item.item().and_downcast::<SidebarRow>() else {
                return;
            };

            // Don't show menu for headers or "All Articles"
            let feed_id = row.feed_id();
            if row.is_header() || feed_id < 0 {
                return;
            }

            let Some(widget) = gesture.widget() else {
                return;
            };

            let popover = gtk::Popover::new();
            popover.set_parent(&widget);
            popover.set_pointing_to(Some(&gtk::gdk::Rectangle::new(x as i32, y as i32, 1, 1)));

            let menu_box = gtk::Box::new(gtk::Orientation::Vertical, 0);
            let mark_btn = gtk::Button::builder()
                .label("Mark All as Read")
                .build();
            mark_btn.add_css_class("flat");

            let popover_ref = popover.clone();
            mark_btn.connect_clicked(move |btn| {
                let _ = btn.activate_action(
                    "win.mark-all-read",
                    Some(&feed_id.to_variant()),
                );
                popover_ref.popdown();
            });

            menu_box.append(&mark_btn);
            popover.set_child(Some(&menu_box));
            popover.popup();
        });

        hbox.add_controller(gesture);
        list_item.set_child(Some(&hbox));
    });

    factory.connect_bind(|_, list_item| {
        let list_item = list_item.downcast_ref::<gtk::ListItem>().unwrap();
        let row = list_item.item().and_downcast::<SidebarRow>().unwrap();
        let hbox = list_item.child().and_downcast::<gtk::Box>().unwrap();
        let label = hbox.first_child().and_downcast::<gtk::Label>().unwrap();
        let badge = hbox.last_child().and_downcast::<gtk::Label>().unwrap();

        label.set_label(&row.label());

        if row.is_header() {
            label.add_css_class("heading");
            list_item.set_selectable(false);
            list_item.set_activatable(false);
        } else {
            label.remove_css_class("heading");
        }

        let count = row.unread_count();
        if count > 0 {
            badge.set_label(&count.to_string());
            badge.set_visible(true);
        } else {
            badge.set_visible(false);
        }
    });

    let selection = gtk::SingleSelection::new(Some(model.clone()));
    selection.set_autoselect(true);

    let list_view = gtk::ListView::new(Some(selection), Some(factory));
    list_view.add_css_class("navigation-sidebar");

    let scrolled = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .vexpand(true)
        .child(&list_view)
        .build();

    let sidebar_box = gtk::Box::new(gtk::Orientation::Vertical, 0);
    sidebar_box.append(&scrolled);

    (sidebar_box, model)
}

pub fn connect_selection<F: Fn(Option<i64>) + 'static>(sidebar_widget: &gtk::Box, callback: F) {
    let scrolled = sidebar_widget.first_child().and_downcast::<gtk::ScrolledWindow>().unwrap();
    let list_view = scrolled.child().and_downcast::<gtk::ListView>().unwrap();
    let selection = list_view.model().and_downcast::<gtk::SingleSelection>().unwrap();

    selection.connect_selection_changed(move |sel, _, _| {
        if let Some(item) = sel.selected_item() {
            let row = item.downcast_ref::<SidebarRow>().unwrap();
            if row.is_header() {
                return;
            }
            let feed_id = row.feed_id();
            if feed_id == -1 {
                callback(None); // "All" selected
            } else {
                callback(Some(feed_id));
            }
        }
    });
}

pub fn refresh_sidebar(model: &gio::ListStore) {
    model.remove_all();

    // "All" row
    let total_unread = database::get_total_unread_count().unwrap_or(0);
    model.append(&SidebarRow::new("All Articles", -1, false, total_unread));

    let sources = database::get_all_sources().unwrap_or_default();
    for source in &sources {
        let feeds = database::get_feeds_for_source(source.id).unwrap_or_default();

        if feeds.len() > 1 {
            // Source header
            model.append(&SidebarRow::new(&source.name, -2, true, 0));
        }

        for feed in &feeds {
            let unread = database::get_unread_count_for_feed(feed.id).unwrap_or(0);
            model.append(&SidebarRow::new(&feed.title, feed.id, false, unread));
        }
    }
}
