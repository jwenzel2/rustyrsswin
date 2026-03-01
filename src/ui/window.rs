use adw::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

use crate::storage::database;
use crate::ui::{add_feed_dialog, article_list, article_view, preferences_dialog, sidebar, subscription_list};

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
    let current_search: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));

    // Sidebar
    let (sidebar_widget, sidebar_model) = sidebar::build_sidebar();

    // Wire article double-click to show detail view
    {
        let content_stack_clone = content_stack.clone();
        let article_model_clone = article_model.clone();
        let sidebar_model_clone = sidebar_model.clone();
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
                sidebar::refresh_sidebar(&sidebar_model_clone);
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

    let search_button = gtk::Button::builder()
        .icon_name("system-search-symbolic")
        .tooltip_text("Search Articles")
        .build();

    let search_entry = gtk::SearchEntry::builder()
        .placeholder_text("Search articles")
        .hexpand(true)
        .build();

    let search_revealer = gtk::Revealer::builder()
        .transition_type(gtk::RevealerTransitionType::SlideDown)
        .reveal_child(false)
        .child(&search_entry)
        .build();

    let title_label = gtk::Label::new(Some("RustyRSS"));
    title_label.add_css_class("title");
    title_label.set_hexpand(true);
    title_label.set_halign(gtk::Align::Center);

    let refresh_button = gtk::Button::builder()
        .icon_name("view-refresh-symbolic")
        .tooltip_text("Refresh Feeds")
        .build();

    // Hamburger menu
    let menu = gio::Menu::new();
    menu.append(Some("Manage Subscriptions"), Some("win.manage-subscriptions"));
    menu.append(Some("Preferences"), Some("win.preferences"));

    let menu_button = gtk::MenuButton::builder()
        .icon_name("open-menu-symbolic")
        .menu_model(&menu)
        .build();

    header.pack_start(&add_button);
    header.pack_start(&search_button);
    header.pack_start(&search_revealer);
    header.set_title_widget(Some(&title_label));
    header.pack_end(&menu_button);
    header.pack_end(&refresh_button);

    // --- Window actions ---

    // mark-article-read action (takes article_id as i64 parameter)
    {
        let action = gio::SimpleAction::new("mark-article-read", Some(&i64::static_variant_type()));
        let article_model = article_model.clone();
        let sidebar_model = sidebar_model.clone();
        action.connect_activate(move |_, param| {
            if let Some(param) = param {
                let article_id: i64 = param.get().unwrap();
                let _ = database::mark_article_read(article_id);

                for i in 0..article_model.n_items() {
                    if let Some(item) = article_model.item(i) {
                        let article_obj = item
                            .downcast_ref::<crate::models::ArticleObject>()
                            .unwrap();
                        if article_obj.article_id() == article_id {
                            article_obj.set_is_read(true);
                            break;
                        }
                    }
                }

                sidebar::refresh_sidebar(&sidebar_model);
            }
        });
        window.add_action(&action);
    }

    // mark-all-read action (takes feed_id as i64 parameter)
    {
        let action = gio::SimpleAction::new("mark-all-read", Some(&i64::static_variant_type()));
        let article_model = article_model.clone();
        let sidebar_model = sidebar_model.clone();
        let current_feed_id = current_feed_id.clone();
        let current_search = current_search.clone();
        action.connect_activate(move |_, param| {
            if let Some(param) = param {
                let feed_id: i64 = param.get().unwrap();
                let _ = database::mark_all_articles_read_for_feed(feed_id);
                sidebar::refresh_sidebar(&sidebar_model);
                let fid = *current_feed_id.borrow();
                let search = current_search.borrow().clone();
                refresh_articles(&article_model, fid, search.as_deref());
            }
        });
        window.add_action(&action);
    }

    // preferences action
    {
        let action = gio::SimpleAction::new("preferences", None);
        let window_ref = window.clone();
        let app = app.clone();
        let article_model = article_model.clone();
        let sidebar_model = sidebar_model.clone();
        let current_feed_id = current_feed_id.clone();
        let current_search = current_search.clone();
        let timer_id: Rc<RefCell<Option<glib::SourceId>>> = Rc::new(RefCell::new(None));
        let timer_id_for_prefs = timer_id.clone();
        let am_for_timer = article_model.clone();
        let sm_for_timer = sidebar_model.clone();
        let cfid_for_timer = current_feed_id.clone();
        let csearch_for_timer = current_search.clone();
        action.connect_activate(move |_, _| {
            let timer_id = timer_id_for_prefs.clone();
            let am = am_for_timer.clone();
            let sm = sm_for_timer.clone();
            let cfid = cfid_for_timer.clone();
            let csearch = csearch_for_timer.clone();
            let app = app.clone();
            preferences_dialog::show_preferences_dialog(&window_ref, move || {
                // Restart the auto-refresh timer with new interval
                start_auto_refresh(&app, &am, &sm, &cfid, &csearch, &timer_id);
            });
        });
        window.add_action(&action);
    }

    // manage-subscriptions action
    {
        let action = gio::SimpleAction::new("manage-subscriptions", None);
        let window_ref = window.clone();
        let article_model = article_model.clone();
        let sidebar_model = sidebar_model.clone();
        let current_feed_id = current_feed_id.clone();
        let current_search = current_search.clone();
        action.connect_activate(move |_, _| {
            let article_model = article_model.clone();
            let sidebar_model = sidebar_model.clone();
            let current_feed_id = current_feed_id.clone();
            let current_search = current_search.clone();
            subscription_list::show_subscription_list(&window_ref, move || {
                sidebar::refresh_sidebar(&sidebar_model);
                let feed_id = *current_feed_id.borrow();
                let search = current_search.borrow().clone();
                refresh_articles(&article_model, feed_id, search.as_deref());
            });
        });
        window.add_action(&action);
    }

    // Add feed button handler
    {
        let window_ref = window.clone();
        let article_model = article_model.clone();
        let sidebar_model = sidebar_model.clone();
        let current_feed_id = current_feed_id.clone();
        let current_search = current_search.clone();
        add_button.connect_clicked(move |_| {
            let article_model = article_model.clone();
            let sidebar_model = sidebar_model.clone();
            let current_feed_id = current_feed_id.clone();
            let current_search = current_search.clone();
            add_feed_dialog::show_add_feed_dialog(&window_ref, move || {
                sidebar::refresh_sidebar(&sidebar_model);
                let feed_id = *current_feed_id.borrow();
                let search = current_search.borrow().clone();
                refresh_articles(&article_model, feed_id, search.as_deref());
            });
        });
    }

    let clear_search = std::rc::Rc::new({
        let article_model = article_model.clone();
        let current_feed_id = current_feed_id.clone();
        let current_search = current_search.clone();
        let search_entry = search_entry.clone();
        let search_revealer = search_revealer.clone();
        let search_button = search_button.clone();
        move || {
            if current_search.borrow().is_some() || search_revealer.reveals_child() {
                *current_search.borrow_mut() = None;
                search_entry.set_text("");
                search_revealer.set_reveal_child(false);
                search_button.set_icon_name("system-search-symbolic");
                search_button.set_tooltip_text(Some("Search Articles"));
                let feed_id = *current_feed_id.borrow();
                refresh_articles(&article_model, feed_id, None);
            } else {
                search_revealer.set_reveal_child(false);
            }
        }
    });

    // Search button + entry handlers
    {
        let current_search_for_click = current_search.clone();
        let search_entry_for_click = search_entry.clone();
        let search_revealer_for_click = search_revealer.clone();
        let clear_search = clear_search.clone();

        search_button.connect_clicked(move |_| {
            let is_searching = current_search_for_click.borrow().is_some();
            if is_searching {
                clear_search();
            } else {
                search_revealer_for_click.set_reveal_child(true);
                search_entry_for_click.grab_focus();
            }
        });

        let article_model = article_model.clone();
        let current_feed_id = current_feed_id.clone();
        let current_search = current_search.clone();
        let search_button = search_button.clone();
        let search_revealer = search_revealer.clone();
        search_entry.connect_changed(move |entry| {
            let text = entry.text().to_string();
            let trimmed = text.trim().to_string();
            let feed_id = *current_feed_id.borrow();
            if trimmed.is_empty() {
                *current_search.borrow_mut() = None;
                search_button.set_icon_name("system-search-symbolic");
                search_button.set_tooltip_text(Some("Search Articles"));
                refresh_articles(&article_model, feed_id, None);
            } else {
                *current_search.borrow_mut() = Some(trimmed.clone());
                search_button.set_icon_name("process-stop-symbolic");
                search_button.set_tooltip_text(Some("Clear Search"));
                search_revealer.set_reveal_child(true);
                refresh_articles(&article_model, feed_id, Some(&trimmed));
            }
        });
    }

    // Wire sidebar selection to filter articles (also clears search)
    {
        let article_model = article_model.clone();
        let current_feed_id = current_feed_id.clone();
        let current_search = current_search.clone();
        let content_stack = content_stack.clone();
        let search_entry = search_entry.clone();
        let search_revealer = search_revealer.clone();
        let search_button = search_button.clone();
        sidebar::connect_selection(&sidebar_widget, move |feed_id| {
            *current_feed_id.borrow_mut() = feed_id;
            if current_search.borrow().is_some() || search_revealer.reveals_child() {
                *current_search.borrow_mut() = None;
                search_entry.set_text("");
                search_revealer.set_reveal_child(false);
                search_button.set_icon_name("system-search-symbolic");
                search_button.set_tooltip_text(Some("Search Articles"));
            }
            content_stack.set_visible_child_name("grid");
            refresh_articles(&article_model, feed_id, None);
        });
    }

    // Clear search when clicking in the content area (article list or detail)
    {
        let clear_search = clear_search.clone();
        let gesture = gtk::GestureClick::new();
        gesture.connect_pressed(move |_, _, _, _| {
            clear_search();
        });
        content_stack.add_controller(gesture);
    }

    // Refresh button handler
    {
        let article_model = article_model.clone();
        let sidebar_model = sidebar_model.clone();
        let current_feed_id = current_feed_id.clone();
        let current_search = current_search.clone();
        refresh_button.connect_clicked(move |btn| {
            btn.set_sensitive(false);
            let article_model = article_model.clone();
            let sidebar_model = sidebar_model.clone();
            let current_feed_id = current_feed_id.clone();
            let current_search = current_search.clone();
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
                let search = current_search.borrow().clone();
                refresh_articles(&article_model, feed_id, search.as_deref());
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
    refresh_articles(&article_model, None, None);

    // Fetch updates from all feeds on startup
    {
        let article_model = article_model.clone();
        let sidebar_model = sidebar_model.clone();
        let current_feed_id = current_feed_id.clone();
        let current_search = current_search.clone();

        let (sender, receiver) = async_channel::bounded::<()>(1);
        std::thread::spawn(move || {
            refresh_all_feeds();
            let _ = sender.send_blocking(());
        });

        glib::spawn_future_local(async move {
            let _ = receiver.recv().await;
            sidebar::refresh_sidebar(&sidebar_model);
            let feed_id = *current_feed_id.borrow();
            let search = current_search.borrow().clone();
            refresh_articles(&article_model, feed_id, search.as_deref());
        });
    }

    // Auto-refresh with configurable interval
    {
        let timer_id: Rc<RefCell<Option<glib::SourceId>>> = Rc::new(RefCell::new(None));
        start_auto_refresh(
            app,
            &article_model,
            &sidebar_model,
            &current_feed_id,
            &current_search,
            &timer_id,
        );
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

fn start_auto_refresh(
    app: &adw::Application,
    article_model: &gio::ListStore,
    sidebar_model: &gio::ListStore,
    current_feed_id: &Rc<RefCell<Option<i64>>>,
    current_search: &Rc<RefCell<Option<String>>>,
    timer_id: &Rc<RefCell<Option<glib::SourceId>>>,
) {
    // Remove old timer if any
    if let Some(old_id) = timer_id.borrow_mut().take() {
        old_id.remove();
    }

    let interval_secs = database::get_refresh_interval_minutes() * 60;

    let app = app.clone();
    let article_model = article_model.clone();
    let sidebar_model = sidebar_model.clone();
    let current_feed_id = current_feed_id.clone();
    let current_search = current_search.clone();
    let timer_id = timer_id.clone();

    let source_id = glib::timeout_add_seconds_local(interval_secs, move || {
        let app = app.clone();
        let article_model = article_model.clone();
        let sidebar_model = sidebar_model.clone();
        let current_feed_id = current_feed_id.clone();
        let current_search = current_search.clone();
        let pre_count = database::get_article_count().unwrap_or(0);

        let (sender, receiver) = async_channel::bounded::<()>(1);
        std::thread::spawn(move || {
            refresh_all_feeds();
            let _ = sender.send_blocking(());
        });

        glib::spawn_future_local(async move {
            let _ = receiver.recv().await;
            sidebar::refresh_sidebar(&sidebar_model);
            let feed_id = *current_feed_id.borrow();
            let search = current_search.borrow().clone();
            refresh_articles(&article_model, feed_id, search.as_deref());

            if database::get_notifications_enabled() {
                let post_count = database::get_article_count().unwrap_or(pre_count);
                if post_count > pre_count {
                    let new_count = post_count - pre_count;
                    let body = if new_count == 1 {
                        "1 new article".to_string()
                    } else {
                        format!("{new_count} new articles")
                    };
                    let notification = gio::Notification::new("RustyRSS");
                    notification.set_body(Some(&body));
                    app.send_notification(Some("new-articles"), &notification);
                }
            }
        });

        glib::ControlFlow::Continue
    });

    *timer_id.borrow_mut() = Some(source_id);
}

fn refresh_articles(model: &gio::ListStore, feed_id: Option<i64>, search_query: Option<&str>) {
    model.remove_all();

    let articles = match search_query
        .map(|q| q.trim())
        .filter(|q| !q.is_empty())
    {
        Some(q) => database::search_articles(feed_id, q).unwrap_or_default(),
        None => match feed_id {
            Some(id) => database::get_articles_for_feed(id).unwrap_or_default(),
            None => database::get_all_articles().unwrap_or_default(),
        },
    };

    for article in &articles {
        model.append(&crate::models::ArticleObject::new(article));
    }
}

fn refresh_all_feeds() {
    use crate::feed::{fetcher, fever, greader};
    use crate::models::SourceType;

    let sources = database::get_all_sources().unwrap_or_default();
    let max_articles = database::get_max_articles_per_feed();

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
                            let _ = database::prune_articles_for_feed(feed.id, max_articles);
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
                                        let _ = database::prune_articles_for_feed(feed.id, max_articles);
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
                                    let _ = database::prune_articles_for_feed(feed.id, max_articles);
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
