import { RefObject, useState } from "react";
import type { Screen } from "../types";

export function TopBar({
  searchRef,
  runSearch,
  alertCount,
  navigate,
}: {
  searchRef: RefObject<HTMLInputElement>;
  runSearch: (q: string) => void;
  alertCount: number;
  navigate: (s: Screen) => void;
}) {
  const [value, setValue] = useState("");
  const [help, setHelp] = useState(false);

  return (
    <header className="topbar">
      <div className="topbar-search">
        <svg className="search-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round">
          <path d="M21 21l-4.35-4.35M17 10.5a6.5 6.5 0 11-13 0 6.5 6.5 0 0113 0z" />
        </svg>
        <input
          ref={searchRef}
          placeholder="What are you working on?  (⌘K)"
          value={value}
          onChange={(e) => setValue(e.target.value)}
          onKeyDown={(e) => e.key === "Enter" && value.trim() && runSearch(value.trim())}
        />
        <button
          className="search-btn"
          onClick={() => value.trim() && runSearch(value.trim())}
        >
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.2" strokeLinecap="round">
            <path d="M21 21l-4.35-4.35M17 10.5a6.5 6.5 0 11-13 0 6.5 6.5 0 0113 0z" />
          </svg>
          Search
        </button>
      </div>
      <div className="topbar-icons">
        <button className="icon-btn" title="Failed pipelines" onClick={() => navigate({ name: "alerts" })}>
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round">
            <path d="M18 8a6 6 0 10-12 0c0 7-3 9-3 9h18s-3-2-3-9M13.7 21a2 2 0 01-3.4 0" />
          </svg>
          {alertCount > 0 && <span className="badge">{alertCount}</span>}
        </button>
        <div className="help-wrap">
          <button className="icon-btn" title="Shortcuts" onClick={() => setHelp((h) => !h)}>
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round">
              <circle cx="12" cy="12" r="9" />
              <path d="M9.5 9a2.5 2.5 0 115 0c0 1.7-2.5 2-2.5 3.5M12 17h.01" />
            </svg>
          </button>
          {help && (
            <div className="help-pop">
              <div className="help-row"><kbd>⌘K</kbd> Focus search</div>
              <div className="help-row"><kbd>Enter</kbd> Search</div>
              <div className="help-row"><kbd>⌘Enter</kbd> Open top result</div>
              <div className="help-row"><kbd>⌘S</kbd> Save ticket</div>
              <div className="help-row"><kbd>Esc</kbd> Back</div>
            </div>
          )}
        </div>
      </div>
    </header>
  );
}
