import { useEffect, useRef, useState } from "react";
import { useAppState } from "../../hooks/useAppState";

export function SearchBar() {
  const { searchQuery, setSearchQuery } = useAppState();
  const [visible, setVisible] = useState(false);
  const [localQuery, setLocalQuery] = useState(searchQuery);
  const inputRef = useRef<HTMLInputElement>(null);
  const timerRef = useRef<number>(0);

  useEffect(() => {
    setLocalQuery(searchQuery);
    if (!searchQuery) setVisible(false);
  }, [searchQuery]);

  const handleChange = (value: string) => {
    setLocalQuery(value);
    clearTimeout(timerRef.current);
    timerRef.current = window.setTimeout(() => {
      setSearchQuery(value);
    }, 300);
  };

  const toggleSearch = () => {
    if (visible && localQuery) {
      setLocalQuery("");
      setSearchQuery("");
      setVisible(false);
    } else if (visible) {
      setVisible(false);
    } else {
      setVisible(true);
      setTimeout(() => inputRef.current?.focus(), 50);
    }
  };

  return (
    <>
      <button
        className="titlebar-btn"
        onClick={toggleSearch}
        title={visible && localQuery ? "Clear Search" : "Search Articles"}
      >
        {visible && localQuery ? "\u2715" : "\u{1F50D}"}
      </button>
      {visible && (
        <input
          ref={inputRef}
          className="search-input"
          type="text"
          placeholder="Search articles..."
          value={localQuery}
          onChange={(e) => handleChange(e.target.value)}
        />
      )}
    </>
  );
}
