import { useState } from "react";
import type { PriorityResult } from "../types";

const COLORS: Record<string, string> = {
  P1: "prio p1",
  P2: "prio p2",
  P3: "prio p3",
  P4: "prio p4",
};

export function PriorityBadge({
  result,
  compact,
}: {
  result: PriorityResult;
  compact?: boolean;
}) {
  const [open, setOpen] = useState(false);
  const cls = (result.level ? COLORS[result.level] : "prio unclear") + (compact ? " compact" : "");

  return (
    <div className="prio-wrap">
      <button className={cls} onClick={() => setOpen((o) => !o)}>
        {result.label}
        {!compact && result.confidence !== null && (
          <span className="prio-conf">Confidence: {result.confidence}%</span>
        )}
      </button>
      {open && (
        <div className="prio-pop">
          <div className="prio-pop-head">
            Evidence
            {result.confidence !== null && (
              <span className="prio-pop-conf">Confidence: {result.confidence}%</span>
            )}
          </div>
          <ul>
            {result.evidence.map((e) => (
              <li key={e}>{e}</li>
            ))}
          </ul>
          <div className="prio-pop-foot">
            Suggested from available engineering evidence · score {result.score}
          </div>
        </div>
      )}
    </div>
  );
}
