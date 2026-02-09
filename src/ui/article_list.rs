use adw::prelude::*;

use crate::models::ArticleObject;

pub fn build_article_grid() -> (gtk::ScrolledWindow, gtk::GridView, gio::ListStore) {
    let model = gio::ListStore::new::<ArticleObject>();
    let selection = gtk::SingleSelection::new(Some(model.clone()));

    let factory = gtk::SignalListItemFactory::new();
    factory.connect_setup(|_, list_item| {
        let list_item = list_item.downcast_ref::<gtk::ListItem>().unwrap();

        // Card container
        let card = gtk::Box::new(gtk::Orientation::Vertical, 6);
        card.add_css_class("card");
        card.add_css_class("article-card");
        card.set_margin_start(8);
        card.set_margin_end(8);
        card.set_margin_top(8);
        card.set_margin_bottom(8);

        // Title
        let title = gtk::Label::new(None);
        title.set_halign(gtk::Align::Start);
        title.set_wrap(true);
        title.set_wrap_mode(gtk::pango::WrapMode::WordChar);
        title.set_lines(2);
        title.set_ellipsize(gtk::pango::EllipsizeMode::End);
        title.add_css_class("heading");
        title.set_widget_name("card-title");

        // Metadata line (feed name + date)
        let meta = gtk::Label::new(None);
        meta.set_halign(gtk::Align::Start);
        meta.set_ellipsize(gtk::pango::EllipsizeMode::End);
        meta.add_css_class("dim-label");
        meta.add_css_class("caption");
        meta.set_widget_name("card-meta");

        // Snippet
        let snippet = gtk::Label::new(None);
        snippet.set_halign(gtk::Align::Start);
        snippet.set_wrap(true);
        snippet.set_wrap_mode(gtk::pango::WrapMode::WordChar);
        snippet.set_lines(3);
        snippet.set_ellipsize(gtk::pango::EllipsizeMode::End);
        snippet.set_widget_name("card-snippet");

        card.append(&title);
        card.append(&meta);
        card.append(&snippet);

        list_item.set_child(Some(&card));
    });

    factory.connect_bind(|_, list_item| {
        let list_item = list_item.downcast_ref::<gtk::ListItem>().unwrap();
        let article = list_item.item().and_downcast::<ArticleObject>().unwrap();
        let card = list_item.child().and_downcast::<gtk::Box>().unwrap();

        let title = find_child_by_name(&card, "card-title")
            .and_downcast::<gtk::Label>()
            .unwrap();
        let meta = find_child_by_name(&card, "card-meta")
            .and_downcast::<gtk::Label>()
            .unwrap();
        let snippet = find_child_by_name(&card, "card-snippet")
            .and_downcast::<gtk::Label>()
            .unwrap();

        title.set_label(&article.title());

        let feed_title = article.feed_title();
        let published = article.published();
        let date_str = format_date(&published);
        if !feed_title.is_empty() {
            meta.set_label(&format!("{feed_title}  •  {date_str}"));
        } else {
            meta.set_label(&date_str);
        }

        snippet.set_label(&article.summary());

        if article.is_read() {
            card.add_css_class("read");
        } else {
            card.remove_css_class("read");
        }

        // Reactively update the card when is_read changes
        let card_for_signal = card.clone();
        let handler_id = article.connect_notify_local(Some("is-read"), move |article, _| {
            if article.is_read() {
                card_for_signal.add_css_class("read");
            } else {
                card_for_signal.remove_css_class("read");
            }
        });
        // Stash the handler ID so we can disconnect in unbind
        unsafe { list_item.set_data("read-handler", handler_id); }
    });

    factory.connect_unbind(|_, list_item| {
        let list_item = list_item.downcast_ref::<gtk::ListItem>().unwrap();
        if let Some(article) = list_item.item().and_downcast::<ArticleObject>() {
            let handler_id: Option<glib::SignalHandlerId> =
                unsafe { list_item.steal_data("read-handler") };
            if let Some(id) = handler_id {
                article.disconnect(id);
            }
        }
    });

    let grid_view = gtk::GridView::builder()
        .model(&selection)
        .factory(&factory)
        .min_columns(1)
        .max_columns(4)
        .build();
    grid_view.add_css_class("article-grid");

    let scrolled = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .vexpand(true)
        .hexpand(true)
        .child(&grid_view)
        .build();

    (scrolled, grid_view, model)
}

pub fn connect_activation<F: Fn(u32) + 'static>(grid_view: &gtk::GridView, callback: F) {
    grid_view.connect_activate(move |_view, position| {
        callback(position);
    });
}

fn find_child_by_name(parent: &gtk::Box, name: &str) -> Option<gtk::Widget> {
    let mut child = parent.first_child();
    while let Some(widget) = child {
        if widget.widget_name() == name {
            return Some(widget);
        }
        child = widget.next_sibling();
    }
    None
}

fn format_date(date_str: &str) -> String {
    if date_str.is_empty() {
        return String::new();
    }
    // Try to parse RFC3339 and format nicely
    if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(date_str) {
        let now = chrono::Utc::now();
        let diff = now.signed_duration_since(dt);
        if diff.num_hours() < 1 {
            format!("{}m ago", diff.num_minutes().max(1))
        } else if diff.num_hours() < 24 {
            format!("{}h ago", diff.num_hours())
        } else if diff.num_days() < 7 {
            format!("{}d ago", diff.num_days())
        } else {
            dt.format("%b %d").to_string()
        }
    } else {
        date_str.to_string()
    }
}
