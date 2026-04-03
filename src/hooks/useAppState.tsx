import {
  createContext,
  useContext,
  useState,
  useCallback,
  useEffect,
  type ReactNode,
} from "react";
import { listen } from "@tauri-apps/api/event";
import type { Article, SidebarData } from "../types";
import * as api from "../api/commands";

interface AppState {
  sidebarData: SidebarData | null;
  articles: Article[];
  selectedFeedId: number | null;
  selectedArticle: Article | null;
  searchQuery: string;
  loading: boolean;
  refreshSidebar: () => Promise<void>;
  refreshArticles: () => Promise<void>;
  selectFeed: (feedId: number | null) => void;
  selectArticle: (article: Article | null) => void;
  setSearchQuery: (query: string) => void;
  markRead: (articleId: number) => Promise<void>;
  markAllRead: (feedId: number) => Promise<void>;
}

const AppStateContext = createContext<AppState | null>(null);

export function AppStateProvider({ children }: { children: ReactNode }) {
  const [sidebarData, setSidebarData] = useState<SidebarData | null>(null);
  const [articles, setArticles] = useState<Article[]>([]);
  const [selectedFeedId, setSelectedFeedId] = useState<number | null>(null);
  const [selectedArticle, setSelectedArticle] = useState<Article | null>(null);
  const [searchQuery, setSearchQueryState] = useState("");
  const [loading, setLoading] = useState(false);

  const refreshSidebar = useCallback(async () => {
    try {
      const data = await api.getSidebarData();
      setSidebarData(data);
    } catch (e) {
      console.error("Failed to load sidebar:", e);
    }
  }, []);

  const refreshArticles = useCallback(async () => {
    setLoading(true);
    try {
      let result: Article[];
      const trimmed = searchQuery.trim();
      if (trimmed) {
        result = await api.searchArticles(selectedFeedId, trimmed);
      } else if (selectedFeedId !== null) {
        result = await api.getArticlesForFeed(selectedFeedId);
      } else {
        result = await api.getAllArticles();
      }
      setArticles(result);
    } catch (e) {
      console.error("Failed to load articles:", e);
    } finally {
      setLoading(false);
    }
  }, [selectedFeedId, searchQuery]);

  const selectFeed = useCallback((feedId: number | null) => {
    setSelectedFeedId(feedId);
    setSelectedArticle(null);
    setSearchQueryState("");
  }, []);

  const selectArticle = useCallback(
    async (article: Article | null) => {
      setSelectedArticle(article);
      if (article && !article.is_read) {
        try {
          await api.markArticleRead(article.id);
          setArticles((prev) =>
            prev.map((a) =>
              a.id === article.id ? { ...a, is_read: true } : a
            )
          );
          refreshSidebar();
        } catch (e) {
          console.error("Failed to mark read:", e);
        }
      }
    },
    [refreshSidebar]
  );

  const setSearchQuery = useCallback((query: string) => {
    setSearchQueryState(query);
    setSelectedArticle(null);
  }, []);

  const markRead = useCallback(
    async (articleId: number) => {
      try {
        await api.markArticleRead(articleId);
        setArticles((prev) =>
          prev.map((a) =>
            a.id === articleId ? { ...a, is_read: true } : a
          )
        );
        refreshSidebar();
      } catch (e) {
        console.error("Failed to mark read:", e);
      }
    },
    [refreshSidebar]
  );

  const markAllRead = useCallback(
    async (feedId: number) => {
      try {
        await api.markAllArticlesReadForFeed(feedId);
        setArticles((prev) =>
          prev.map((a) =>
            a.feed_id === feedId ? { ...a, is_read: true } : a
          )
        );
        refreshSidebar();
      } catch (e) {
        console.error("Failed to mark all read:", e);
      }
    },
    [refreshSidebar]
  );

  // Initial load
  useEffect(() => {
    refreshSidebar();
    refreshArticles();
  }, [refreshSidebar, refreshArticles]);

  // Listen for backend refresh events
  useEffect(() => {
    const unlisten = listen("feeds-refreshed", () => {
      refreshSidebar();
      refreshArticles();
    });
    return () => {
      unlisten.then((fn) => fn());
    };
  }, [refreshSidebar, refreshArticles]);

  return (
    <AppStateContext.Provider
      value={{
        sidebarData,
        articles,
        selectedFeedId,
        selectedArticle,
        searchQuery,
        loading,
        refreshSidebar,
        refreshArticles,
        selectFeed,
        selectArticle,
        setSearchQuery,
        markRead,
        markAllRead,
      }}
    >
      {children}
    </AppStateContext.Provider>
  );
}

export function useAppState() {
  const ctx = useContext(AppStateContext);
  if (!ctx) throw new Error("useAppState must be used within AppStateProvider");
  return ctx;
}
