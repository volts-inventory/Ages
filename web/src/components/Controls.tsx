// The run-setup + pacing control bar. Owns the seed/cells/years/realistic form and the
// play/pause/step/speed transport, wired to the feed hook.

import { useState } from "react";
import type { FeedApi } from "../feed/store";
import { Badge } from "./ui";

const SPEED_STEPS = [0, 60, 150, 350, 800]; // ms-per-keyframe; 0 = fastest

export function Controls({ feed }: { feed: FeedApi }) {
  const { state } = feed;
  const [seed, setSeed] = useState("7");
  const [cells, setCells] = useState("");
  const [years, setYears] = useState("");
  const [realistic, setRealistic] = useState(false);
  const [speedIdx, setSpeedIdx] = useState(0);

  const live = state.status === "connecting" || state.status === "streaming";

  const start = () => {
    feed.connect({
      seed: Number(seed) || 0,
      cells: cells ? Number(cells) : undefined,
      years: years ? Number(years) : undefined,
      realistic,
    });
  };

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

      <div className="run-form">
        <label className="field">
          <span>Seed</span>
          <input
            value={seed}
            onChange={(e) => setSeed(e.target.value.replace(/[^0-9]/g, ""))}
            inputMode="numeric"
            disabled={live}
            size={8}
          />
        </label>
        <label className="field">
          <span>Cells</span>
          <input
            value={cells}
            onChange={(e) => setCells(e.target.value.replace(/[^0-9]/g, ""))}
            placeholder="10242"
            disabled={live}
            size={6}
          />
        </label>
        <label className="field">
          <span>Years</span>
          <input
            value={years}
            onChange={(e) => setYears(e.target.value.replace(/[^0-9]/g, ""))}
            placeholder="∞"
            disabled={live}
            size={6}
          />
        </label>
        <label className="field field-check">
          <input
            type="checkbox"
            checked={realistic}
            onChange={(e) => setRealistic(e.target.checked)}
            disabled={live}
          />
          <span>Realistic</span>
        </label>

        {live ? (
          <button className="btn btn-stop" onClick={feed.disconnect}>
            Stop
          </button>
        ) : (
          <button className="btn btn-go" onClick={start}>
            Grow world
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
