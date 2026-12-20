import { useEffect, useState } from "react";
import { api } from "../lib/api";
import type { Screen, TicketSummary } from "../types";
import { StatusPill } from "./StatusPill";

export function SavedScreen({ navigate }: { navigate: (s: Screen) => void }) {
  const [saved, setSaved] = useState<TicketSummary[]>([]);

  useEffect(() => {
    api.listSaved().then(setSaved).catch(() => {});
  }, []);

  return (
    <div className="screen">
      <h1 className="page-title">Saved</h1>
      {saved.length === 0 ? (
        <p className="muted">Nothing saved yet. Open a ticket and press ⌘S.</p>
      ) : (
        <section className="panel" style={{ marginTop: 16 }}>
          <div className="ticket-list">
            {saved.map((t) => (
              <button key={t.id} className="ticket-row" onClick={() => navigate({ name: "ticket", id: t.id })}>
                <div className="ticket-main">
                  <span className="ticket-id">{t.id}</span>
                  <span className="ticket-title">{t.title}</span>
                </div>
                <div className="ticket-meta">
                  <span className="muted">{t.created}</span>
                  <StatusPill status={t.status} />
                </div>
              </button>
            ))}
          </div>
        </section>
      )}
    </div>
  );
}
