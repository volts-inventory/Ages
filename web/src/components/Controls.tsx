// The run-setup + pacing control bar. Run defaults, limits, and profile labels come from the backend
// config (fetched on load); this component hardcodes no backend-owned value.

import { useState } from "react";
import type { ServerConfig } from "../api/client";
import type { FeedApi } from "../feed/store";
import { Badge } from "./ui";

const SPEED_STEPS = [0, 60, 150, 350, 800]; // ms-per-keyframe; 0 = fastest

export function Controls({ feed, config }: { feed: FeedApi; config: ServerConfig }) {
  const { state } = feed;
  const realisticProfile = config.profiles.find((p) => p.realistic);
  const [seed, setSeed] = useState(() => String(config.defaults.seed));
  const [cells, setCells] = useState("");
  const [years, setYears] = useState("");
  const [realistic, setRealistic] = useState(config.defaults.realistic);
  const [speedIdx, setSpeedIdx] = useState(0);

  const live = state.status === "connecting" || state.status === "streaming";

  const start = () => {
    // Clamp the requested cell count to the backend's advertised limits (or omit for the default).
    let cellCount: number | undefined;
    if (cells) {
      const n = Number(cells);
      cellCount = Math.min(config.limits.max_cells, Math.max(config.limits.min_cells, n));
    }
    feed.connect({
      seed: Number(seed) || 0,
      cells: cellCount,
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
      <div
        className="brand"
        title={`ages-server ${config.server_version} · feed schema v${config.feed_schema_version}`}
      >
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
            placeholder={String(config.defaults.cells)}
            title={`${config.limits.min_cells}–${config.limits.max_cells}`}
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
        <label className="field field-check" title={realisticProfile?.label}>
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
        <label
          className="speed"
          title={`A new world snapshot lands every ${config.keyframe_cadence} sim-years; the slider paces the view, not the kernel.`}
        >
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
