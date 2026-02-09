use adw::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

use crate::storage::database;
use crate::ui::{add_feed_dialog, article_list, article_view, sidebar};

pub fn build_window(app: &adw::Application) -> adw::ApplicationWindow {
    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("RustyRSS")
        .default_width(1000)
        .default_height(700)
        .build();

    // Load CSS
    let css_provider = gtk::CssProvider::new();
    css_provider.load_from_string(include_str!("style.css"));
    gtk::style_context_add_provider_for_display(
        &gtk::gdk::Display::default().expect("Could not get default display"),
        &css_provider,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );

    // Content stack: article grid vs article detail view
    let content_stack = gtk::Stack::new();
    content_stack.set_transition_type(gtk::StackTransitionType::SlideLeftRight);

    // Article grid
    let (grid_scrolled, grid_view, article_model) = article_list::build_article_grid();
    content_stack.add_named(&grid_scrolled, Some("grid"));

    // Article detail view (placeholder, replaced on article click)
    let article_detail = article_view::build_article_view_placeholder();
    content_stack.add_named(&article_detail, Some("detail"));

    // Shared state for current filter
    let current_feed_id: Rc<RefCell<Option<i64>>> = Rc::new(RefCell::new(None));

    // Sidebar
    let (sidebar_widget, sidebar_model) = sidebar::build_sidebar();

    // Wire sidebar selection to filter articles
    {
        let article_model = article_model.clone();
        let current_feed_id = current_feed_id.clone();
        let content_stack = content_stack.clone();
        sidebar::connect_selection(&sidebar_widget, move |feed_id| {
            *current_feed_id.borrow_mut() = feed_id;
            content_stack.set_visible_child_name("grid");
            refresh_articles(&article_model, feed_id);
        });
    }

    // Wire article double-click to show detail view
    {
        let content_stack_clone = content_stack.clone();
        let article_model_clone = article_model.clone();
        article_list::connect_activation(&grid_view, move |position| {
            let Some(item) = article_model_clone.item(position) else {
                return;
            };
            let article_obj = item
                .downcast_ref::<crate::models::ArticleObject>()
                .unwrap();
            let article = article_obj.to_article();

            // Mark as read
            if !article.is_read {
                let _ = database::mark_article_read(article.id);
                article_obj.set_is_read(true);
            }

            // Build and show detail view
            let detail = article_view::build_article_detail(&article, {
                let stack = content_stack_clone.clone();
                move || {
                    stack.set_visible_child_name("grid");
                }
            });

            // Replace detail page in stack
            if let Some(existing) = content_stack_clone.child_by_name("detail") {
                content_stack_clone.remove(&existing);
            }
            content_stack_clone.add_named(&detail, Some("detail"));
            content_stack_clone.set_visible_child_name("detail");
        });
    }

    // Header bar
    let header = adw::HeaderBar::new();

    let add_button = gtk::Button::builder()
        .icon_name("list-add-symbolic")
        .tooltip_text("Add Feed")
        .build();

    let refresh_button = gtk::Button::builder()
        .icon_name("view-refresh-symbolic")
        .tooltip_text("Refresh Feeds")
        .build();

    header.pack_start(&add_button);
    header.pack_end(&refresh_button);

    // Add feed button handler
    {
        let window_ref = window.clone();
        let article_model = article_model.clone();
        let sidebar_model = sidebar_model.clone();
        let current_feed_id = current_feed_id.clone();
        add_button.connect_clicked(move |_| {
            let article_model = article_model.clone();
            let sidebar_model = sidebar_model.clone();
            let current_feed_id = current_feed_id.clone();
            add_feed_dialog::show_add_feed_dialog(&window_ref, move || {
                sidebar::refresh_sidebar(&sidebar_model);
                let feed_id = *current_feed_id.borrow();
                refresh_articles(&article_model, feed_id);
            });
        });
    }

    // Refresh button handler
    {
        let article_model = article_model.clone();
        let sidebar_model = sidebar_model.clone();
        let current_feed_id = current_feed_id.clone();
        refresh_button.connect_clicked(move |btn| {
            btn.set_sensitive(false);
            let article_model = article_model.clone();
            let sidebar_model = sidebar_model.clone();
            let current_feed_id = current_feed_id.clone();
            let btn = btn.clone();

            let (sender, receiver) = async_channel::bounded::<()>(1);
            std::thread::spawn(move || {
                refresh_all_feeds();
                let _ = sender.send_blocking(());
            });

            glib::spawn_future_local(async move {
                let _ = receiver.recv().await;
                sidebar::refresh_sidebar(&sidebar_model);
                let feed_id = *current_feed_id.borrow();
                refresh_articles(&article_model, feed_id);
                btn.set_sensitive(true);
            });
        });
    }

    // Navigation split view
    let split_view = adw::NavigationSplitView::new();

    let sidebar_page = adw::NavigationPage::builder()
        .title("Feeds")
        .child(&sidebar_widget)
        .build();

    let content_box = gtk::Box::new(gtk::Orientation::Vertical, 0);
    content_box.append(&header);
    content_box.append(&content_stack);
    content_stack.set_vexpand(true);

    let content_page = adw::NavigationPage::builder()
        .title("RustyRSS")
        .child(&content_box)
        .build();

    split_view.set_sidebar(Some(&sidebar_page));
    split_view.set_content(Some(&content_page));

    window.set_content(Some(&split_view));

    // Initial load
    sidebar::refresh_sidebar(&sidebar_model);
    refresh_articles(&article_model, None);

    // Auto-refresh every 5 minutes
    {
        let article_model = article_model.clone();
        let sidebar_model = sidebar_model.clone();
        let current_feed_id = current_feed_id.clone();
        glib::timeout_add_seconds_local(300, move || {
            let article_model = article_model.clone();
            let sidebar_model = sidebar_model.clone();
            let current_feed_id = current_feed_id.clone();

            let (sender, receiver) = async_channel::bounded::<()>(1);
            std::thread::spawn(move || {
                refresh_all_feeds();
                let _ = sender.send_blocking(());
            });

            glib::spawn_future_local(async move {
                let _ = receiver.recv().await;
                sidebar::refresh_sidebar(&sidebar_model);
                let feed_id = *current_feed_id.borrow();
                refresh_articles(&article_model, feed_id);
            });

            glib::ControlFlow::Continue
        });
    }

    // Keyboard shortcut: Escape to go back from article detail to grid
    {
        let content_stack = content_stack.clone();
        let controller = gtk::EventControllerKey::new();
        controller.connect_key_pressed(move |_, key, _, _| {
            if key == gtk::gdk::Key::Escape {
                content_stack.set_visible_child_name("grid");
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        });
        window.add_controller(controller);
    }

    window
}

fn refresh_articles(model: &gio::ListStore, feed_id: Option<i64>) {
    model.remove_all();

    let articles = match feed_id {
        Some(id) => database::get_articles_for_feed(id).unwrap_or_default(),
        None => database::get_all_articles().unwrap_or_default(),
    };

    for article in &articles {
        model.append(&crate::models::ArticleObject::new(article));
    }
}

fn refresh_all_feeds() {
    use crate::feed::{fetcher, fever, greader};
    use crate::models::SourceType;

    let sources = database::get_all_sources().unwrap_or_default();

    for source in &sources {
        match source.source_type {
            SourceType::Url => {
                let feeds = database::get_feeds_for_source(source.id).unwrap_or_default();
                for feed in &feeds {
                    match fetcher::fetch_feed(&feed.feed_url) {
                        Ok(fetched) => {
                            for mut article in fetched.articles {
                                article.feed_id = feed.id;
                                let _ = database::insert_article(&article);
                            }
                            let _ = database::update_feed_last_fetched(feed.id);
                        }
                        Err(e) => log::error!("Failed to refresh feed {}: {e}", feed.feed_url),
                    }
                }
            }
            SourceType::GReader => {
                if let Some(ref creds) = source.credentials {
                    if let Some(ref token) = creds.auth_token {
                        let feeds =
                            database::get_feeds_for_source(source.id).unwrap_or_default();
                        for feed in &feeds {
                            if let Some(ref remote_id) = feed.remote_id {
                                match greader::fetch_stream_contents(
                                    &source.url,
                                    token,
                                    remote_id,
                                    50,
                                ) {
                                    Ok(items) => {
                                        for mut article in items {
                                            article.feed_id = feed.id;
                                            let _ = database::insert_article(&article);
                                        }
                                        let _ = database::update_feed_last_fetched(feed.id);
                                    }
                                    Err(e) => log::error!(
                                        "Failed to refresh GReader feed {}: {e}",
                                        feed.title
                                    ),
                                }
                            }
                        }
                    }
                }
            }
            SourceType::Fever => {
                if let Some(ref creds) = source.credentials {
                    if let Some(ref api_key) = creds.api_key {
                        match fever::fetch_items(&source.url, api_key, None) {
                            Ok(items) => {
                                let feeds =
                                    database::get_feeds_for_source(source.id).unwrap_or_default();
                                for mut article in items {
                                    if let Some(feed) = feeds.iter().find(|f| {
                                        f.remote_id.as_ref().and_then(|r| r.parse::<i64>().ok())
                                            == Some(article.feed_id)
                                    }) {
                                        article.feed_id = feed.id;
                                        let _ = database::insert_article(&article);
                                    }
                                }
                                for feed in &feeds {
                                    let _ = database::update_feed_last_fetched(feed.id);
                                }
                            }
                            Err(e) => log::error!("Failed to refresh Fever feeds: {e}"),
                        }
                    }
                }
            }
        }
    }
}
