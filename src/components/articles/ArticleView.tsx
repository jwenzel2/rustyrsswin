import { useAppState } from "../../hooks/useAppState";
import * as api from "../../api/commands";

export function ArticleView() {
  const { selectedArticle, selectArticle } = useAppState();

  if (!selectedArticle) return null;

  const article = selectedArticle;
  const bodyHtml =
    article.content || article.summary || "<p>No content available.</p>";

  const metaParts: string[] = [];
  if (article.author) metaParts.push(article.author);
  if (article.published) {
    try {
      const dt = new Date(article.published);
      metaParts.push(
        dt.toLocaleDateString("en-US", {
          year: "numeric",
          month: "long",
          day: "numeric",
          hour: "2-digit",
          minute: "2-digit",
        })
      );
    } catch {
      metaParts.push(article.published);
    }
  }
  if (article.feed_title) metaParts.push(article.feed_title);

  const handleLinkClick = (e: React.MouseEvent) => {
    const target = e.target as HTMLElement;
    const anchor = target.closest("a");
    if (anchor) {
      e.preventDefault();
      const href = anchor.getAttribute("href");
      if (href) api.openInBrowser(href);
    }
  };

  return (
    <div className="article-view">
      <div className="article-view-bar">
        <button
          className="article-view-back"
          onClick={() => selectArticle(null)}
        >
          &larr; Back
        </button>
        <div className="article-view-spacer" />
        {article.url && (
          <button
            className="article-view-open"
            onClick={() => api.openInBrowser(article.url!)}
          >
            Open in Browser
          </button>
        )}
      </div>
      <div className="article-view-content">
        <h1>{article.title}</h1>
        {metaParts.length > 0 && (
          <p className="article-view-meta">
            {metaParts.join("  \u2022  ")}
          </p>
        )}
        <hr />
        <div
          className="article-view-body"
          dangerouslySetInnerHTML={{ __html: bodyHtml }}
          onClick={handleLinkClick}
        />
      </div>
    </div>
  );
}
