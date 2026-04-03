import { Sidebar } from "../sidebar/Sidebar";
import { TitleBar } from "./TitleBar";
import { ArticleGrid } from "../articles/ArticleGrid";
import { ArticleView } from "../articles/ArticleView";
import { useAppState } from "../../hooks/useAppState";
import { useEffect } from "react";

export function AppLayout() {
  const { selectedArticle, selectArticle } = useAppState();

  useEffect(() => {
    const handler = (e: KeyboardEvent) => {
      if (e.key === "Escape" && selectedArticle) {
        selectArticle(null);
      }
    };
    window.addEventListener("keydown", handler);
    return () => window.removeEventListener("keydown", handler);
  }, [selectedArticle, selectArticle]);

  return (
    <div className="app-layout">
      <Sidebar />
      <div className="content-area">
        <TitleBar />
        <div className="content-main">
          {selectedArticle ? <ArticleView /> : <ArticleGrid />}
        </div>
      </div>
    </div>
  );
}
