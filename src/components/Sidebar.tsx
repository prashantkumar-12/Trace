import type { Screen } from "../types";

const NAV: { key: Screen["name"]; label: string; icon: string }[] = [
  { key: "home", label: "Home", icon: "M3 11l9-8 9 8M5 9.5V21h5v-6h4v6h5V9.5" },
  { key: "tickets", label: "Tickets", icon: "M4 5h16v5a2 2 0 000 4v5H4v-5a2 2 0 000-4V5z" },
  { key: "pipelines", label: "Pipelines", icon: "M5 7a2 2 0 100-4 2 2 0 000 4zm14 14a2 2 0 100-4 2 2 0 000 4zM5 7v6a4 4 0 004 4h6m0 0" },
  { key: "changes", label: "Changes", icon: "M8 3v12m0 0a3 3 0 103 3m-3-3a3 3 0 013-3h5a3 3 0 003-3V6m0 0a3 3 0 10-.01 0" },
  { key: "alerts", label: "Alerts", icon: "M12 9v4m0 4h.01M10.3 3.9L1.8 18a2 2 0 001.7 3h17a2 2 0 001.7-3L13.7 3.9a2 2 0 00-3.4 0z" },
  { key: "saved", label: "Saved", icon: "M5 4h14v17l-7-4-7 4V4z" },
  { key: "sources", label: "Sources", icon: "M4 7c0-1.1 3.6-2 8-2s8 .9 8 2-3.6 2-8 2-8-.9-8-2zm0 0v10c0 1.1 3.6 2 8 2s8-.9 8-2V7m-16 5c0 1.1 3.6 2 8 2s8-.9 8-2" },
  { key: "settings", label: "Settings", icon: "M12 15a3 3 0 100-6 3 3 0 000 6zm7.4-3a7.4 7.4 0 00-.1-1l2-1.6-2-3.4-2.4 1a7.4 7.4 0 00-1.7-1l-.4-2.6h-4l-.4 2.6a7.4 7.4 0 00-1.7 1l-2.4-1-2 3.4L6.7 11a7.4 7.4 0 000 2l-2 1.6 2 3.4 2.4-1a7.4 7.4 0 001.7 1l.4 2.6h4l.4-2.6a7.4 7.4 0 001.7-1l2.4 1 2-3.4-2-1.6c.1-.3.1-.7.1-1z" },
];

export function Sidebar({
  screen,
  navigate,
  recent,
  runSearch,
}: {
  screen: Screen;
  navigate: (s: Screen) => void;
  recent: string[];
  runSearch: (q: string) => void;
}) {
  const profile = localStorage.getItem("profileName") || "Engineer";
  const role = localStorage.getItem("profileRole") || "Data Engineering";
  const initials = profile
    .split(" ")
    .map((w) => w[0])
    .join("")
    .slice(0, 2)
    .toUpperCase();

  return (
    <aside className="sidebar">
      <div className="brand">
        <div className="brand-mark">T</div>
        <div>
          <div className="brand-name">TRACE</div>
          <div className="brand-sub">Engineering Hub</div>
        </div>
      </div>

      <nav className="nav">
        {NAV.map((item) => (
          <button
            key={item.key}
            className={"nav-item" + (screen.name === item.key ? " active" : "")}
            onClick={() => navigate({ name: item.key } as Screen)}
          >
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.7" strokeLinecap="round" strokeLinejoin="round">
              <path d={item.icon} />
            </svg>
            {item.label}
          </button>
        ))}
      </nav>

      {recent.length > 0 && (
        <div className="recent-block">
          <div className="recent-title">Recent searches</div>
          {recent.slice(0, 5).map((r) => (
            <button key={r} className="recent-item" onClick={() => runSearch(r)}>
              <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.7" strokeLinecap="round">
                <path d="M12 8v4l3 2M21 12a9 9 0 11-18 0 9 9 0 0118 0z" />
              </svg>
              <span>{r}</span>
            </button>
          ))}
        </div>
      )}

      <div className="sidebar-user">
        <div className="avatar">{initials}</div>
        <div>
          <div className="user-name">{profile}</div>
          <div className="user-role">{role}</div>
        </div>
      </div>
    </aside>
  );
}
