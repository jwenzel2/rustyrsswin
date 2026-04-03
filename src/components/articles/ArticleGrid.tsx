import { useAppState } from "../../hooks/useAppState";
import { ArticleCard } from "./ArticleCard";

export function ArticleGrid() {
  const { articles, loading } = useAppState();

  if (loading) {
    return (
      <div className="article-grid-empty">Loading articles...</div>
    );
  }

  if (articles.length === 0) {
    return (
      <div className="article-grid-empty">
        No articles to display. Add a feed to get started.
      </div>
    );
  }

  return (
    <div className="article-grid">
      {articles.map((article) => (
        <ArticleCard key={article.id} article={article} />
      ))}
    </div>
  );
}
