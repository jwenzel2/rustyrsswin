import { useEffect, useState } from "react";
import type { AppSettings } from "../../types";
import * as api from "../../api/commands";

interface Props {
  onClose: () => void;
}

const INTERVAL_OPTIONS = [
  { value: 5, label: "5 minutes" },
  { value: 10, label: "10 minutes" },
  { value: 15, label: "15 minutes" },
  { value: 30, label: "30 minutes" },
  { value: 60, label: "60 minutes" },
];

export function PreferencesDialog({ onClose }: Props) {
  const [settings, setSettings] = useState<AppSettings | null>(null);

  useEffect(() => {
    api.getSettings().then(setSettings);
  }, []);

  const save = async (updated: AppSettings) => {
    setSettings(updated);
    try {
      await api.updateSettings(updated);
      await api.restartAutoRefresh();
    } catch (e) {
      console.error("Failed to save settings:", e);
    }
  };

  if (!settings) return null;

  return (
    <div className="dialog-overlay" onClick={onClose}>
      <div className="dialog" onClick={(e) => e.stopPropagation()}>
        <div className="dialog-header">
          <h2>Preferences</h2>
          <button className="dialog-close" onClick={onClose}>
            &times;
          </button>
        </div>
        <div className="dialog-body">
          <div className="pref-group">
            <label className="pref-label">Auto-refresh interval</label>
            <select
              className="dialog-input"
              value={settings.refresh_interval_minutes}
              onChange={(e) =>
                save({
                  ...settings,
                  refresh_interval_minutes: Number(e.target.value),
                })
              }
            >
              {INTERVAL_OPTIONS.map((opt) => (
                <option key={opt.value} value={opt.value}>
                  {opt.label}
                </option>
              ))}
            </select>
          </div>

          <div className="pref-group">
            <label className="pref-label">Max articles per feed</label>
            <input
              type="number"
              className="dialog-input"
              min={50}
              max={2000}
              step={10}
              value={settings.max_articles_per_feed}
              onChange={(e) =>
                save({
                  ...settings,
                  max_articles_per_feed: Number(e.target.value),
                })
              }
            />
            <span className="pref-hint">
              Oldest articles beyond this limit are pruned on refresh
            </span>
          </div>

          <div className="pref-group">
            <label className="pref-label pref-row">
              <span>New article notifications</span>
              <input
                type="checkbox"
                checked={settings.notifications_enabled}
                onChange={(e) =>
                  save({
                    ...settings,
                    notifications_enabled: e.target.checked,
                  })
                }
              />
            </label>
            <span className="pref-hint">
              Show a notification after auto-refresh when new articles arrive
            </span>
          </div>
        </div>
      </div>
    </div>
  );
}
