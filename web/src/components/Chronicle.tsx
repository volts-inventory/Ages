// The narration chronicle: a live log of beats, diagnostics, and the terminal line, newest last.

import { useEffect, useRef } from "react";
import type { LogEntry } from "../feed/store";

export function Chronicle({ log, terminal }: { log: LogEntry[]; terminal?: string }) {
  const endRef = useRef<HTMLDivElement>(null);

  // Keep the newest entry in view as the run unfolds.
  useEffect(() => {
    endRef.current?.scrollIntoView({ block: "end" });
  }, [log.length]);

  return (
    <aside className="chronicle">
      <header className="chronicle-head">Chronicle</header>
      <div className="chronicle-body">
        {log.length === 0 ? (
          <p className="chronicle-empty">The history of this world will be written here.</p>
        ) : (
          log.map((e) => (
            <div
              key={e.id}
              className={`chron-row chron-${e.kind}${e.tier ? ` chron-tier-${e.tier}` : ""}`}
            >
              <span className="chron-tick">{e.tick.toLocaleString()}</span>
              <span className="chron-text">{e.text}</span>
              {e.count > 1 && <span className="chron-count">×{e.count}</span>}
            </div>
          ))
        )}
        <div ref={endRef} />
      </div>
      {terminal && <footer className="chronicle-foot">{terminal}</footer>}
    </aside>
  );
}
