import { useState } from "react";
import { useAppState } from "../../hooks/useAppState";
import { ContextMenu } from "../common/ContextMenu";

export function Sidebar() {
  const { sidebarData, selectedFeedId, selectFeed, markAllRead } =
    useAppState();
  const [contextMenu, setContextMenu] = useState<{
    x: number;
    y: number;
    feedId: number;
  } | null>(null);

  if (!sidebarData) return <div className="sidebar">Loading...</div>;

  const handleContextMenu = (e: React.MouseEvent, feedId: number) => {
    e.preventDefault();
    setContextMenu({ x: e.clientX, y: e.clientY, feedId });
  };

  return (
    <div className="sidebar">
      <div className="sidebar-header">Feeds</div>
      <div className="sidebar-list">
        <div
          className={`sidebar-item ${selectedFeedId === null ? "active" : ""}`}
          onClick={() => selectFeed(null)}
        >
          <span className="sidebar-item-label">All Articles</span>
          {sidebarData.total_unread > 0 && (
            <span className="sidebar-badge">{sidebarData.total_unread}</span>
          )}
        </div>

        {sidebarData.sources.map((source) => (
          <div key={source.id}>
            {source.feeds.length > 1 && (
              <div className="sidebar-header-item">{source.name}</div>
            )}
            {source.feeds.map((feed) => (
              <div
                key={feed.id}
                className={`sidebar-item ${selectedFeedId === feed.id ? "active" : ""}`}
                onClick={() => selectFeed(feed.id)}
                onContextMenu={(e) => handleContextMenu(e, feed.id)}
              >
                <span className="sidebar-item-label">{feed.title}</span>
                {feed.unread_count > 0 && (
                  <span className="sidebar-badge">{feed.unread_count}</span>
                )}
              </div>
            ))}
          </div>
        ))}
      </div>

      {contextMenu && (
        <ContextMenu
          x={contextMenu.x}
          y={contextMenu.y}
          onClose={() => setContextMenu(null)}
          items={[
            {
              label: "Mark All as Read",
              onClick: () => {
                markAllRead(contextMenu.feedId);
                setContextMenu(null);
              },
            },
          ]}
        />
      )}
    </div>
  );
}
