import { useEffect, useState } from "react";
import type { Source, Feed } from "../../types";
import * as api from "../../api/commands";
import { EditSourceDialog } from "./EditSourceDialog";

interface Props {
  onClose: () => void;
  onChanged: () => Promise<void>;
}

interface SourceWithFeeds {
  source: Source;
  feeds: Feed[];
}

export function SubscriptionList({ onClose, onChanged }: Props) {
  const [data, setData] = useState<SourceWithFeeds[]>([]);
  const [editSourceId, setEditSourceId] = useState<number | null>(null);
  const [confirmDelete, setConfirmDelete] = useState<number | null>(null);

  const loadData = async () => {
    try {
      const sources = await api.getAllSources();
      const result: SourceWithFeeds[] = [];
      for (const source of sources) {
        const feeds = await api.getFeedsForSource(source.id);
        result.push({ source, feeds });
      }
      setData(result);
    } catch (e) {
      console.error("Failed to load subscriptions:", e);
    }
  };

  useEffect(() => {
    loadData();
  }, []);

  const handleDelete = async (sourceId: number) => {
    try {
      await api.deleteSource(sourceId);
      await onChanged();
      await loadData();
      setConfirmDelete(null);
    } catch (e) {
      console.error("Failed to delete source:", e);
    }
  };

  const typeLabel = (type: string) => {
    switch (type) {
      case "Url":
        return "Direct URL";
      case "GReader":
        return "GReader (FreshRSS)";
      case "Fever":
        return "Fever API";
      default:
        return type;
    }
  };

  return (
    <div className="dialog-overlay" onClick={onClose}>
      <div
        className="dialog dialog-wide"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="dialog-header">
          <h2>Manage Subscriptions</h2>
          <button className="dialog-close" onClick={onClose}>
            &times;
          </button>
        </div>
        <div className="dialog-body dialog-scrollable">
          {data.length === 0 ? (
            <p className="dialog-empty">
              No subscriptions yet. Use the + button to add feeds.
            </p>
          ) : (
            data.map(({ source, feeds }) => (
              <div key={source.id} className="subscription-group">
                <div className="subscription-group-header">
                  <strong>{source.name}</strong>
                  <span className="subscription-type">
                    {typeLabel(source.source_type)}
                  </span>
                </div>
                {feeds.map((feed) => (
                  <div key={feed.id} className="subscription-feed">
                    <div className="subscription-feed-title">{feed.title}</div>
                    <div className="subscription-feed-url">
                      {feed.site_url || feed.feed_url}
                    </div>
                  </div>
                ))}
                <div className="subscription-actions">
                  {source.source_type !== "Url" && (
                    <button
                      className="btn-flat"
                      onClick={() => setEditSourceId(source.id)}
                    >
                      Edit Connection
                    </button>
                  )}
                  {confirmDelete === source.id ? (
                    <span className="confirm-delete">
                      Remove all feeds?{" "}
                      <button
                        className="btn-danger"
                        onClick={() => handleDelete(source.id)}
                      >
                        Yes
                      </button>
                      <button
                        className="btn-flat"
                        onClick={() => setConfirmDelete(null)}
                      >
                        Cancel
                      </button>
                    </span>
                  ) : (
                    <button
                      className="btn-danger"
                      onClick={() => setConfirmDelete(source.id)}
                    >
                      Remove
                    </button>
                  )}
                </div>
              </div>
            ))
          )}
        </div>
      </div>

      {editSourceId !== null && (
        <EditSourceDialog
          sourceId={editSourceId}
          onClose={() => setEditSourceId(null)}
          onDone={async () => {
            await onChanged();
            await loadData();
            setEditSourceId(null);
          }}
        />
      )}
    </div>
  );
}
