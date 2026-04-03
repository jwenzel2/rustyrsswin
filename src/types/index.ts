export interface Article {
  id: number;
  feed_id: number;
  remote_id?: string;
  title: string;
  author: string | null;
  summary: string | null;
  content: string | null;
  url: string | null;
  published: string | null;
  is_read: boolean;
  is_saved: boolean;
  feed_title: string | null;
}

export interface Feed {
  id: number;
  source_id: number;
  title: string;
  feed_url: string;
  site_url: string | null;
  remote_id: string | null;
  last_fetched: string | null;
}

export type SourceType = "Url" | "GReader" | "Fever";

export interface Source {
  id: number;
  name: string;
  source_type: SourceType;
  url: string;
  created_at: string;
}

export interface SidebarFeed {
  id: number;
  title: string;
  unread_count: number;
}

export interface SidebarSource {
  id: number;
  name: string;
  source_type: SourceType;
  feeds: SidebarFeed[];
}

export interface SidebarData {
  total_unread: number;
  sources: SidebarSource[];
}

export interface AppSettings {
  refresh_interval_minutes: number;
  max_articles_per_feed: number;
  notifications_enabled: boolean;
}

export interface SourceDetail {
  id: number;
  name: string;
  source_type: SourceType;
  url: string;
  username: string;
  has_password: boolean;
}
