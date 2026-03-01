use adw::prelude::*;
use webkit6::prelude::*;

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

    // Open in Browser button in action bar
    if let Some(ref url) = article.url {
        if !url.is_empty() {
            let spacer = gtk::Box::new(gtk::Orientation::Horizontal, 0);
            spacer.set_hexpand(true);
            action_bar.append(&spacer);

            let open_button = gtk::Button::builder()
                .icon_name("external-link-symbolic")
                .tooltip_text("Open in Browser")
                .build();
            open_button.add_css_class("flat");
            let url_clone = url.clone();
            open_button.connect_clicked(move |_| {
                let _ = webbrowser::open(&url_clone);
            });
            action_bar.append(&open_button);
        }
    }

    outer.append(&action_bar);
    outer.append(&gtk::Separator::new(gtk::Orientation::Horizontal));

    // Build HTML content for WebView
    let body_html = article
        .content
        .as_deref()
        .or(article.summary.as_deref())
        .unwrap_or("<p>No content available.</p>");

    let clean_html = ammonia::clean(body_html);

    // Build metadata line
    let mut meta_parts = Vec::new();
    if let Some(ref author) = article.author {
        if !author.is_empty() {
            meta_parts.push(glib::markup_escape_text(author).to_string());
        }
    }
    if let Some(ref published) = article.published {
        if !published.is_empty() {
            if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(published) {
                meta_parts.push(dt.format("%B %d, %Y at %H:%M").to_string());
            } else {
                meta_parts.push(glib::markup_escape_text(published).to_string());
            }
        }
    }
    if let Some(ref feed_title) = article.feed_title {
        if !feed_title.is_empty() {
            meta_parts.push(glib::markup_escape_text(feed_title).to_string());
        }
    }

    let meta_html = if meta_parts.is_empty() {
        String::new()
    } else {
        format!("<p class=\"meta\">{}</p>", meta_parts.join("  &bull;  "))
    };

    let title_escaped = glib::markup_escape_text(&article.title);

    // Detect dark/light theme
    let style_manager = adw::StyleManager::default();
    let is_dark = style_manager.is_dark();
    let (bg_color, fg_color, link_color, meta_color) = if is_dark {
        ("#1e1e1e", "#e0e0e0", "#6cb4ee", "#999")
    } else {
        ("#fafafa", "#1a1a1a", "#1a73e8", "#666")
    };

    let full_html = format!(
        r#"<!DOCTYPE html>
<html>
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<style>
    * {{ margin: 0; padding: 0; box-sizing: border-box; }}
    body {{
        font-family: system-ui, -apple-system, sans-serif;
        font-size: 16px;
        line-height: 1.6;
        color: {fg_color};
        background: {bg_color};
        padding: 24px;
        max-width: 800px;
        margin: 0 auto;
    }}
    h1 {{
        font-size: 1.6em;
        margin-bottom: 8px;
        line-height: 1.3;
    }}
    .meta {{
        color: {meta_color};
        font-size: 0.9em;
        margin-bottom: 16px;
    }}
    hr {{
        border: none;
        border-top: 1px solid {meta_color}40;
        margin: 16px 0;
    }}
    a {{ color: {link_color}; }}
    img {{ max-width: 100%; height: auto; border-radius: 4px; }}
    pre, code {{
        background: {meta_color}20;
        border-radius: 4px;
        padding: 2px 6px;
        font-size: 0.9em;
    }}
    pre {{ padding: 12px; overflow-x: auto; }}
    pre code {{ background: none; padding: 0; }}
    blockquote {{
        border-left: 3px solid {link_color};
        padding-left: 12px;
        margin: 12px 0;
        color: {meta_color};
    }}
    p, ul, ol {{ margin-bottom: 12px; }}
</style>
</head>
<body>
<h1>{title_escaped}</h1>
{meta_html}
<hr>
{clean_html}
</body>
</html>"#
    );

    // WebView
    let webview = webkit6::WebView::new();
    webview.set_vexpand(true);
    webview.set_hexpand(true);

    // Transparent background to blend with app
    let bg = gtk::gdk::RGBA::new(0.0, 0.0, 0.0, 0.0);
    webview.set_background_color(&bg);

    webview.load_html(&full_html, None);

    // Intercept navigation to open links in external browser
    webview.connect_decide_policy(|_webview, decision, decision_type| {
        if decision_type == webkit6::PolicyDecisionType::NavigationAction {
            if let Some(nav_decision) = decision.downcast_ref::<webkit6::NavigationPolicyDecision>() {
                if let Some(mut nav_action) = nav_decision.navigation_action() {
                    if let Some(request) = nav_action.request() {
                        if let Some(uri) = request.uri() {
                            let uri_str = uri.as_str();
                            // Only intercept user-initiated link clicks, not our initial load
                            if uri_str.starts_with("http://") || uri_str.starts_with("https://") {
                                if nav_action.navigation_type() == webkit6::NavigationType::LinkClicked {
                                    let _ = webbrowser::open(uri_str);
                                    decision.ignore();
                                    return true;
                                }
                            }
                        }
                    }
                }
            }
        }
        false
    });

    outer.append(&webview);
    outer
}
