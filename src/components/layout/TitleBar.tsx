import { useState } from "react";
import { useAppState } from "../../hooks/useAppState";
import { SearchBar } from "../common/SearchBar";
import { AddFeedDialog } from "../dialogs/AddFeedDialog";
import { SubscriptionList } from "../dialogs/SubscriptionList";
import { PreferencesDialog } from "../dialogs/PreferencesDialog";
import * as api from "../../api/commands";

export function TitleBar() {
  const { refreshSidebar, refreshArticles } = useAppState();
  const [showAddFeed, setShowAddFeed] = useState(false);
  const [showSubscriptions, setShowSubscriptions] = useState(false);
  const [showPreferences, setShowPreferences] = useState(false);
  const [menuOpen, setMenuOpen] = useState(false);
  const [refreshing, setRefreshing] = useState(false);

  const handleRefresh = async () => {
    setRefreshing(true);
    try {
      await api.refreshAllFeeds();
      await refreshSidebar();
      await refreshArticles();
    } catch (e) {
      console.error("Refresh failed:", e);
    } finally {
      setRefreshing(false);
    }
  };

  const handleDone = async () => {
    await refreshSidebar();
    await refreshArticles();
  };

  return (
    <div className="titlebar">
      <button
        className="titlebar-btn"
        onClick={() => setShowAddFeed(true)}
        title="Add Feed"
      >
        +
      </button>
      <SearchBar />
      <div className="titlebar-title">RustyRSS</div>
      <button
        className="titlebar-btn"
        onClick={handleRefresh}
        disabled={refreshing}
        title="Refresh Feeds"
      >
        {refreshing ? "\u23F3" : "\u{21BB}"}
      </button>
      <div className="menu-container">
        <button
          className="titlebar-btn"
          onClick={() => setMenuOpen(!menuOpen)}
          title="Menu"
        >
          &#8942;
        </button>
        {menuOpen && (
          <div className="dropdown-menu">
            <button
              onClick={() => {
                setMenuOpen(false);
                setShowSubscriptions(true);
              }}
            >
              Manage Subscriptions
            </button>
            <button
              onClick={() => {
                setMenuOpen(false);
                setShowPreferences(true);
              }}
            >
              Preferences
            </button>
          </div>
        )}
      </div>

      {showAddFeed && (
        <AddFeedDialog
          onClose={() => setShowAddFeed(false)}
          onDone={handleDone}
        />
      )}
      {showSubscriptions && (
        <SubscriptionList
          onClose={() => setShowSubscriptions(false)}
          onChanged={handleDone}
        />
      )}
      {showPreferences && (
        <PreferencesDialog onClose={() => setShowPreferences(false)} />
      )}
    </div>
  );
}
