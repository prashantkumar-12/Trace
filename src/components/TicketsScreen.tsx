import { useEffect, useState } from "react";
import { api } from "../lib/api";
import type { Screen, TicketSummary } from "../types";
import { StatusPill } from "./StatusPill";

export function TicketsScreen({ navigate }: { navigate: (s: Screen) => void }) {
  const [tickets, setTickets] = useState<TicketSummary[]>([]);

  useEffect(() => {
    api.listTickets().then(setTickets).catch(() => {});
  }, []);

  return (
    <div className="screen">
      <h1 className="page-title">Tickets</h1>
      <p className="muted">{tickets.length} tickets in the local knowledge base</p>
      <section className="panel" style={{ marginTop: 16 }}>
        <div className="ticket-list">
          {tickets.map((t) => (
            <button key={t.id} className="ticket-row" onClick={() => navigate({ name: "ticket", id: t.id })}>
              <div className="ticket-main">
                <span className="ticket-id">{t.id}</span>
                <span className="ticket-title">{t.title}</span>
              </div>
              <div className="ticket-mid">
                {t.repos.length > 0 && <span className="muted">{t.repos.join(", ")}</span>}
              </div>
              <div className="ticket-meta">
                <span className="muted">{t.created}</span>
                <StatusPill status={t.status} />
              </div>
            </button>
          ))}
        </div>
      </section>
    </div>
  );
}
