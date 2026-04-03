import { invoke } from "@tauri-apps/api/core";
import type {
  Article,
  Feed,
  SidebarData,
  AppSettings,
  Source,
  SourceDetail,
} from "../types";

// Sidebar
export const getSidebarData = () => invoke<SidebarData>("get_sidebar_data");

// Sources
export const getAllSources = () => invoke<Source[]>("get_all_sources");
export const deleteSource = (sourceId: number) =>
  invoke("delete_source", { sourceId });
export const getSourceDetail = (sourceId: number) =>
  invoke<SourceDetail>("get_source_detail", { sourceId });

// Feeds
export const getAllFeeds = () => invoke<Feed[]>("get_all_feeds");
export const getFeedsForSource = (sourceId: number) =>
  invoke<Feed[]>("get_feeds_for_source", { sourceId });

// Articles
export const getAllArticles = () => invoke<Article[]>("get_all_articles");
export const getArticlesForFeed = (feedId: number) =>
  invoke<Article[]>("get_articles_for_feed", { feedId });
export const searchArticles = (feedId: number | null, query: string) =>
  invoke<Article[]>("search_articles", { feedId, query });
export const markArticleRead = (articleId: number) =>
  invoke("mark_article_read", { articleId });
export const markArticleSaved = (articleId: number, saved: boolean) =>
  invoke("mark_article_saved", { articleId, saved });
export const markAllArticlesReadForFeed = (feedId: number) =>
  invoke("mark_all_articles_read_for_feed", { feedId });

// Add / Connect
export const addFeedByUrl = (url: string) =>
  invoke("add_feed_by_url", { url });
export const connectGreaderServer = (
  serverUrl: string,
  username: string,
  password: string
) => invoke("connect_greader_server", { serverUrl, username, password });
export const connectFeverServer = (
  serverUrl: string,
  username: string,
  password: string
) => invoke("connect_fever_server", { serverUrl, username, password });

// Edit connections
export const editGreaderConnection = (
  sourceId: number,
  serverUrl: string,
  username: string,
  password: string
) =>
  invoke("edit_greader_connection", {
    sourceId,
    serverUrl,
    username,
    password,
  });
export const editFeverConnection = (
  sourceId: number,
  serverUrl: string,
  username: string,
  password: string
) =>
  invoke("edit_fever_connection", { sourceId, serverUrl, username, password });

// Refresh
export const refreshAllFeeds = () => invoke("refresh_all_feeds");

// Settings
export const getSettings = () => invoke<AppSettings>("get_settings");
export const updateSettings = (settings: AppSettings) =>
  invoke("update_settings", { settings });
export const restartAutoRefresh = () => invoke("restart_auto_refresh");

// Utility
export const openInBrowser = (url: string) =>
  invoke("open_in_browser", { url });
export const getTotalUnreadCount = () =>
  invoke<number>("get_total_unread_count");
