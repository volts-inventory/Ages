// The top control bar: brand, the "New world" button (opens the seed/profile dialog), the run
// transport (pause/step/speed), the lineage-vocabulary picker, and the live status pill.

import { useState } from "react";
import { LINEAGES, type LineageSelection } from "../feed/lineages";
import type { FeedApi } from "../feed/store";
import { Badge } from "./ui";

const SPEED_STEPS = [0, 60, 150, 350, 800]; // ms-per-keyframe; 0 = fastest

export function Controls({ feed, onNewWorld }: { feed: FeedApi; onNewWorld: () => void }) {
  const { state } = feed;
  const [speedIdx, setSpeedIdx] = useState(0);
  const live = state.status === "connecting" || state.status === "streaming";

  const onSpeed = (idx: number) => {
    setSpeedIdx(idx);
    feed.setDelay(SPEED_STEPS[idx]);
  };

  return (
    <div className="controls">
      <div className="brand">
        <span className="brand-name">Ages</span>
        <span className="brand-tag">give it a number, get a world</span>
      </div>

      <div className="run-actions">
        <button className="btn btn-go" onClick={onNewWorld}>
          New world
        </button>
        {live && (
          <button className="btn btn-stop" onClick={feed.disconnect}>
            Stop
          </button>
        )}
      </div>

      <div className="transport">
        <button
          className="btn btn-icon"
          onClick={state.paused ? feed.resume : feed.pause}
          disabled={!live}
          title={state.paused ? "Resume" : "Pause"}
        >
          {state.paused ? "▶" : "⏸"}
        </button>
        <button
          className="btn btn-icon"
          onClick={feed.step}
          disabled={!live || !state.paused}
          title="Step one keyframe"
        >
          ⏭
        </button>
        <label className="speed">
          <span>Speed</span>
          <input
            type="range"
            min={0}
            max={SPEED_STEPS.length - 1}
            value={speedIdx}
            onChange={(e) => onSpeed(Number(e.target.value))}
          />
        </label>
        <label
          className="lineage-picker"
          title={
            "Which vocabulary names the emergent capabilities and eras. Auto names each " +
            "civilization by the road it actually walked (classified from its realized " +
            "capability bits); a specific lineage forces that vocabulary. Display-only — " +
            "the simulation and its record are identical either way."
          }
        >
          <span>Lineage</span>
          <select
            value={state.lineage}
            onChange={(e) => feed.setLineage(e.target.value as LineageSelection)}
          >
            <option value="auto">Auto (classified)</option>
            {LINEAGES.map((l) => (
              <option key={l.id} value={l.id}>
                {l.label}
              </option>
            ))}
          </select>
        </label>
      </div>

      <StatusPill feed={feed} />
    </div>
  );
}

function StatusPill({ feed }: { feed: FeedApi }) {
  const { state } = feed;
  const tick = state.keyframe?.macro_tick ?? 0;
  const epoch = state.keyframe?.epoch;
  let tone: "muted" | "accent" | "good" | "warn" | "danger" = "muted";
  let label = "idle";
  switch (state.status) {
    case "connecting":
      tone = "accent";
      label = "connecting…";
      break;
    case "streaming":
      tone = state.paused ? "warn" : "good";
      label = state.paused ? "paused" : "live";
      break;
    case "ended":
      tone = "muted";
      label = "ended";
      break;
    case "error":
      tone = "danger";
      label = "error";
      break;
  }
  return (
    <div className="status-pill">
      <Badge tone={tone}>{label}</Badge>
      {state.status !== "idle" && (
        <span className="status-meta">
          year {tick.toLocaleString()}
          {epoch ? ` · ${epoch.replace(/_/g, " ")}` : ""}
        </span>
      )}
    </div>
  );
}
