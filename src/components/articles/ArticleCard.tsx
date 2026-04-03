import { useState } from "react";
import type { Article } from "../../types";
import { useAppState } from "../../hooks/useAppState";
import { ContextMenu } from "../common/ContextMenu";
import * as api from "../../api/commands";

function formatDate(dateStr: string | null): string {
  if (!dateStr) return "";
  try {
    const dt = new Date(dateStr);
    const now = new Date();
    const diffMs = now.getTime() - dt.getTime();
    const diffMins = Math.floor(diffMs / 60000);
    const diffHours = Math.floor(diffMs / 3600000);
    const diffDays = Math.floor(diffMs / 86400000);

    if (diffMins < 60) return `${Math.max(1, diffMins)}m ago`;
    if (diffHours < 24) return `${diffHours}h ago`;
    if (diffDays < 7) return `${diffDays}d ago`;
    return dt.toLocaleDateString("en-US", { month: "short", day: "numeric" });
  } catch {
    return dateStr;
  }
}

interface ArticleCardProps {
  article: Article;
}

export function ArticleCard({ article }: ArticleCardProps) {
  const { selectArticle, markRead } = useAppState();
  const [contextMenu, setContextMenu] = useState<{
    x: number;
    y: number;
  } | null>(null);

  const meta = [article.feed_title, formatDate(article.published)]
    .filter(Boolean)
    .join("  \u2022  ");

  const handleContextMenu = (e: React.MouseEvent) => {
    e.preventDefault();
    setContextMenu({ x: e.clientX, y: e.clientY });
  };

  return (
    <>
      <div
        className={`article-card ${article.is_read ? "read" : ""}`}
        onClick={() => selectArticle(article)}
        onContextMenu={handleContextMenu}
      >
        <div className="article-card-title">{article.title}</div>
        {meta && <div className="article-card-meta">{meta}</div>}
        {article.summary && (
          <div className="article-card-snippet">{article.summary}</div>
        )}
      </div>
      {contextMenu && (
        <ContextMenu
          x={contextMenu.x}
          y={contextMenu.y}
          onClose={() => setContextMenu(null)}
          items={[
            {
              label: "Open in Browser",
              onClick: () => {
                if (article.url) api.openInBrowser(article.url);
                setContextMenu(null);
              },
              disabled: !article.url,
            },
            {
              label: "Mark as Read",
              onClick: () => {
                markRead(article.id);
                setContextMenu(null);
              },
              disabled: article.is_read,
            },
          ]}
        />
      )}
    </>
  );
}
