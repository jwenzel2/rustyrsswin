use glib::prelude::*;
use glib::subclass::prelude::*;
use glib::Properties;
use std::cell::RefCell;

#[derive(Debug, Clone)]
pub struct Article {
    pub id: i64,
    pub feed_id: i64,
    pub remote_id: Option<String>,
    pub title: String,
    pub author: Option<String>,
    pub summary: Option<String>,
    pub content: Option<String>,
    pub url: Option<String>,
    pub published: Option<String>,
    pub is_read: bool,
    pub is_saved: bool,
    // Denormalized for display
    pub feed_title: Option<String>,
}

impl Default for Article {
    fn default() -> Self {
        Self {
            id: 0,
            feed_id: 0,
            remote_id: None,
            title: String::new(),
            author: None,
            summary: None,
            content: None,
            url: None,
            published: None,
            is_read: false,
            is_saved: false,
            feed_title: None,
        }
    }
}

// GObject subclass for use in GTK4 ListView/GridView models
mod imp {
    use super::*;

    #[derive(Default, Properties)]
    #[properties(wrapper_type = super::ArticleObject)]
    pub struct ArticleObject {
        #[property(get, set)]
        pub title: RefCell<String>,
        #[property(get, set)]
        pub author: RefCell<String>,
        #[property(get, set)]
        pub summary: RefCell<String>,
        #[property(get, set)]
        pub content: RefCell<String>,
        #[property(get, set)]
        pub url: RefCell<String>,
        #[property(get, set)]
        pub published: RefCell<String>,
        #[property(get, set)]
        pub feed_title: RefCell<String>,
        #[property(get, set)]
        pub is_read: RefCell<bool>,
        #[property(get, set)]
        pub article_id: RefCell<i64>,
        #[property(get, set)]
        pub feed_id: RefCell<i64>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for ArticleObject {
        const NAME: &'static str = "RustyRssArticleObject";
        type Type = super::ArticleObject;
    }

    #[glib::derived_properties]
    impl ObjectImpl for ArticleObject {}
}

glib::wrapper! {
    pub struct ArticleObject(ObjectSubclass<imp::ArticleObject>);
}

impl ArticleObject {
    pub fn new(article: &Article) -> Self {
        let obj: Self = glib::Object::builder()
            .property("title", &article.title)
            .property("author", article.author.as_deref().unwrap_or(""))
            .property("summary", article.summary.as_deref().unwrap_or(""))
            .property("content", article.content.as_deref().unwrap_or(""))
            .property("url", article.url.as_deref().unwrap_or(""))
            .property("published", article.published.as_deref().unwrap_or(""))
            .property("feed-title", article.feed_title.as_deref().unwrap_or(""))
            .property("is-read", article.is_read)
            .property("article-id", article.id)
            .property("feed-id", article.feed_id)
            .build();
        obj
    }

    pub fn to_article(&self) -> Article {
        Article {
            id: self.article_id(),
            feed_id: self.feed_id(),
            remote_id: None,
            title: self.title(),
            author: Some(self.author()).filter(|s| !s.is_empty()),
            summary: Some(self.summary()).filter(|s| !s.is_empty()),
            content: Some(self.content()).filter(|s| !s.is_empty()),
            url: Some(self.url()).filter(|s| !s.is_empty()),
            published: Some(self.published()).filter(|s| !s.is_empty()),
            is_read: self.is_read(),
            is_saved: false,
            feed_title: Some(self.feed_title()).filter(|s| !s.is_empty()),
        }
    }
}
