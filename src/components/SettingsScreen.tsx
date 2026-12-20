import { useEffect, useState } from "react";
import { api } from "../lib/api";
import type { Theme } from "../App";

function StoredInput({
  label,
  storageKey,
  placeholder,
}: {
  label: string;
  storageKey: string;
  placeholder: string;
}) {
  const [value, setValue] = useState(localStorage.getItem(storageKey) || "");
  return (
    <label className="field">
      <span className="field-label">{label}</span>
      <input
        className="text-input"
        placeholder={placeholder}
        value={value}
        onChange={(e) => {
          setValue(e.target.value);
          localStorage.setItem(storageKey, e.target.value);
        }}
      />
    </label>
  );
}

export function SettingsScreen({
  theme,
  setTheme,
}: {
  theme: Theme;
  setTheme: (t: Theme) => void;
}) {
  const [rulesPath, setRulesPath] = useState("");
  const [rules, setRules] = useState("");

  useEffect(() => {
    api.rulesFilePath().then(setRulesPath).catch(() => {});
    api.getRules().then(setRules).catch(() => {});
  }, []);

  return (
    <div className="screen">
      <h1 className="page-title">Settings</h1>

      <section className="panel">
        <div className="panel-head"><h3>Privacy</h3></div>
        <div className="pad">
          <p className="privacy-line">All engineering data is processed locally on this machine.</p>
          <p className="muted">No analytics. No telemetry. No cloud sync. No external data transfer.</p>
        </div>
      </section>

      <section className="panel">
        <div className="panel-head"><h3>Appearance</h3></div>
        <div className="pad">
          <div className="seg">
            <button className={"seg-btn" + (theme === "light" ? " on" : "")} onClick={() => setTheme("light")}>Light</button>
            <button className={"seg-btn" + (theme === "dark" ? " on" : "")} onClick={() => setTheme("dark")}>Dark</button>
          </div>
        </div>
      </section>

      <section className="panel">
        <div className="panel-head"><h3>Profile</h3></div>
        <div className="pad fields">
          <StoredInput label="Name" storageKey="profileName" placeholder="Your name" />
          <StoredInput label="Team" storageKey="profileRole" placeholder="Data Engineering" />
        </div>
      </section>

      <section className="panel">
        <div className="panel-head"><h3>Quick action links (optional)</h3></div>
        <div className="pad fields">
          <StoredInput label="Jira base URL" storageKey="jiraBase" placeholder="https://yourcompany.atlassian.net" />
          <StoredInput label="Bitbucket URL" storageKey="bitbucketBase" placeholder="https://bitbucket.org/yourworkspace" />
          <StoredInput label="Airflow URL" storageKey="airflowBase" placeholder="https://airflow.yourcompany.com" />
        </div>
      </section>

      <section className="panel">
        <div className="panel-head"><h3>Priority rules</h3></div>
        <div className="pad">
          <p className="muted">
            Priority suggestions use deterministic local scoring. Definitions and
            thresholds are configurable — edit this file and restart TRACE:
          </p>
          <p className="mono small">{rulesPath}</p>
          <pre className="rules-view">{rules}</pre>
        </div>
      </section>
    </div>
  );
}
