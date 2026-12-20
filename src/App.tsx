import { useCallback, useEffect, useRef, useState } from "react";
import { Sidebar } from "./components/Sidebar";
import { TopBar } from "./components/TopBar";
import { HomeScreen } from "./components/HomeScreen";
import { TicketView } from "./components/TicketView";
import { SourcesScreen } from "./components/SourcesScreen";
import { SettingsScreen } from "./components/SettingsScreen";
import { TicketsScreen } from "./components/TicketsScreen";
import { PipelinesScreen } from "./components/PipelinesScreen";
import { ChangesScreen } from "./components/ChangesScreen";
import { SavedScreen } from "./components/SavedScreen";
import { api } from "./lib/api";
import type { Screen } from "./types";

export type Theme = "light" | "dark";

export default function App() {
  const [screen, setScreen] = useState<Screen>({ name: "home" });
  const [, setHistory] = useState<Screen[]>([]);
  const [recent, setRecent] = useState<string[]>([]);
  const [alertCount, setAlertCount] = useState(0);
  const [theme, setTheme] = useState<Theme>(
    (localStorage.getItem("theme") as Theme) || "light"
  );
  const searchRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    document.documentElement.dataset.theme = theme;
    localStorage.setItem("theme", theme);
  }, [theme]);

  const refreshMeta = useCallback(() => {
    api.recentSearches().then(setRecent).catch(() => {});
    api
      .listPipelines()
      .then((p) => setAlertCount(p.filter((x) => x.status === "Failed").length))
      .catch(() => {});
  }, []);

  useEffect(refreshMeta, [refreshMeta]);

  const navigate = useCallback((next: Screen) => {
    setScreen((cur) => {
      setHistory((h) => [...h, cur].slice(-20));
      return next;
    });
  }, []);

  const goBack = useCallback(() => {
    setHistory((h) => {
      if (h.length === 0) {
        setScreen({ name: "home" });
        return h;
      }
      setScreen(h[h.length - 1]);
      return h.slice(0, -1);
    });
  }, []);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      const mod = e.metaKey || e.ctrlKey;
      if (mod && e.key.toLowerCase() === "k") {
        e.preventDefault();
        searchRef.current?.focus();
        searchRef.current?.select();
      } else if (e.key === "Escape") {
        goBack();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [goBack]);

  const runSearch = (q: string) => {
    navigate({ name: "home", query: q });
    setTimeout(refreshMeta, 300);
  };

  return (
    <div className="app">
      <Sidebar screen={screen} navigate={navigate} recent={recent} runSearch={runSearch} />
      <div className="main-col">
        <TopBar
          searchRef={searchRef}
          runSearch={runSearch}
          alertCount={alertCount}
          navigate={navigate}
        />
        <main className="main">
          {screen.name === "home" && (
            <HomeScreen query={screen.query} navigate={navigate} runSearch={runSearch} />
          )}
          {screen.name === "ticket" && (
            <TicketView id={screen.id} navigate={navigate} goBack={goBack} />
          )}
          {screen.name === "tickets" && <TicketsScreen navigate={navigate} />}
          {screen.name === "pipelines" && <PipelinesScreen navigate={navigate} filter="all" />}
          {screen.name === "alerts" && <PipelinesScreen navigate={navigate} filter="failed" />}
          {screen.name === "changes" && <ChangesScreen navigate={navigate} />}
          {screen.name === "sources" && <SourcesScreen />}
          {screen.name === "settings" && <SettingsScreen theme={theme} setTheme={setTheme} />}
          {screen.name === "saved" && <SavedScreen navigate={navigate} />}
        </main>
      </div>
    </div>
  );
}
