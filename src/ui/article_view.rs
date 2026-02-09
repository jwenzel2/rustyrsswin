use adw::prelude::*;

use crate::models::Article;

pub fn build_article_view_placeholder() -> gtk::Box {
    let container = gtk::Box::new(gtk::Orientation::Vertical, 0);
    let label = gtk::Label::new(Some("Select an article to read"));
    label.add_css_class("dim-label");
    label.set_vexpand(true);
    label.set_valign(gtk::Align::Center);
    container.append(&label);
    container
}

pub fn build_article_detail<F: Fn() + 'static>(article: &Article, on_back: F) -> gtk::Box {
    let outer = gtk::Box::new(gtk::Orientation::Vertical, 0);

    // Back button bar
    let action_bar = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    action_bar.set_margin_start(12);
    action_bar.set_margin_end(12);
    action_bar.set_margin_top(8);
    action_bar.set_margin_bottom(8);

    let back_button = gtk::Button::builder()
        .icon_name("go-previous-symbolic")
        .tooltip_text("Back to articles")
        .build();
    back_button.add_css_class("flat");
    back_button.connect_clicked(move |_| on_back());
    action_bar.append(&back_button);

    let back_label = gtk::Label::new(Some("Back"));
    back_label.add_css_class("dim-label");
    action_bar.append(&back_label);

    outer.append(&action_bar);
    outer.append(&gtk::Separator::new(gtk::Orientation::Horizontal));

    // Scrollable content
    let scrolled = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .vexpand(true)
        .build();

    let content_box = gtk::Box::new(gtk::Orientation::Vertical, 12);
    content_box.set_margin_start(24);
    content_box.set_margin_end(24);
    content_box.set_margin_top(24);
    content_box.set_margin_bottom(24);
    content_box.set_halign(gtk::Align::Fill);
    content_box.set_valign(gtk::Align::Start);

    // Title
    let title = gtk::Label::new(Some(&article.title));
    title.set_halign(gtk::Align::Start);
    title.set_wrap(true);
    title.set_wrap_mode(gtk::pango::WrapMode::WordChar);
    title.add_css_class("title-1");
    title.set_selectable(true);
    content_box.append(&title);

    // Metadata line
    let mut meta_parts = Vec::new();
    if let Some(ref author) = article.author {
        if !author.is_empty() {
            meta_parts.push(author.clone());
        }
    }
    if let Some(ref published) = article.published {
        if !published.is_empty() {
            if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(published) {
                meta_parts.push(dt.format("%B %d, %Y at %H:%M").to_string());
            } else {
                meta_parts.push(published.clone());
            }
        }
    }
    if let Some(ref feed_title) = article.feed_title {
        if !feed_title.is_empty() {
            meta_parts.push(feed_title.clone());
        }
    }

    if !meta_parts.is_empty() {
        let meta_label = gtk::Label::new(Some(&meta_parts.join("  •  ")));
        meta_label.set_halign(gtk::Align::Start);
        meta_label.set_wrap(true);
        meta_label.add_css_class("dim-label");
        content_box.append(&meta_label);
    }

    // Separator
    content_box.append(&gtk::Separator::new(gtk::Orientation::Horizontal));

    // Article content
    let body_text = article
        .content
        .as_deref()
        .or(article.summary.as_deref())
        .unwrap_or("No content available.");

    // Use a plain text rendering of the content
    let plain_text = html2text::from_read(body_text.as_bytes(), 80).unwrap_or_default();

    let body = gtk::Label::new(Some(&plain_text));
    body.set_halign(gtk::Align::Start);
    body.set_valign(gtk::Align::Start);
    body.set_wrap(true);
    body.set_wrap_mode(gtk::pango::WrapMode::WordChar);
    body.set_selectable(true);
    body.set_hexpand(true);
    content_box.append(&body);

    // Open in Browser button
    if let Some(ref url) = article.url {
        if !url.is_empty() {
            let button_box = gtk::Box::new(gtk::Orientation::Horizontal, 0);
            button_box.set_halign(gtk::Align::Center);
            button_box.set_margin_top(24);
            button_box.set_margin_bottom(24);

            let open_button = gtk::Button::builder()
                .label("Open in Browser")
                .build();
            open_button.add_css_class("suggested-action");
            open_button.add_css_class("pill");

            let url_clone = url.clone();
            open_button.connect_clicked(move |_| {
                let _ = webbrowser::open(&url_clone);
            });

            button_box.append(&open_button);
            content_box.append(&button_box);
        }
    }

    scrolled.set_child(Some(&content_box));
    outer.append(&scrolled);
    outer
}
