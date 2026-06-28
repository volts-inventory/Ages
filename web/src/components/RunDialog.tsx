// The "grow a world" dialog: asks for the seed and the profile (and, under Advanced, grid size and
// run length) before starting a run. Profiles come from the backend `/api/config`, so the choices
// stay in sync with the kernel.

import { useEffect, useState } from "react";
import type { RunParams, ServerConfig } from "../api/client";

export function RunDialog({
  open,
  config,
  live,
  onStart,
  onClose,
}: {
  open: boolean;
  config: ServerConfig;
  live: boolean;
  onStart: (p: RunParams) => void;
  onClose: () => void;
}) {
  const [seed, setSeed] = useState(String(config.defaults.seed));
  const [profileIdx, setProfileIdx] = useState(() => {
    const i = config.profiles.findIndex((p) => p.realistic === config.defaults.realistic);
    return i >= 0 ? i : 0;
  });
  const [cells, setCells] = useState("");
  const [years, setYears] = useState("");
  const [advanced, setAdvanced] = useState(false);

  // Esc closes the dialog only when there's a running world to return to.
  useEffect(() => {
    if (!open) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape" && live) onClose();
      if (e.key === "Enter") submit();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [open, live, seed, profileIdx, cells, years]);

  if (!open) return null;

  const profile = config.profiles[profileIdx] ?? config.profiles[0];

  const title = (realistic: boolean) => (realistic ? "Realistic" : "Every-world-civ");

  const submit = () => {
    let cellCount: number | undefined;
    if (cells) {
      const n = Number(cells);
      cellCount = Math.min(config.limits.max_cells, Math.max(config.limits.min_cells, n));
    }
    onStart({
      seed: Number(seed) || 0,
      cells: cellCount,
      years: years ? Number(years) : undefined,
      realistic: !!profile?.realistic,
    });
  };

  const randomSeed = () => setSeed(String(Math.floor(Math.random() * 1_000_000)));

  return (
    <div className="modal-overlay" onClick={() => live && onClose()}>
      <div className="modal" onClick={(e) => e.stopPropagation()} role="dialog" aria-modal="true">
        <h2 className="modal-title">Grow a world</h2>
        <p className="modal-sub">
          Give it a number, choose how readily life arises, and watch its whole deep-time history unfold.
        </p>

        <label className="modal-field">
          <span>Seed</span>
          <div className="seed-row">
            <input
              value={seed}
              onChange={(e) => setSeed(e.target.value.replace(/[^0-9]/g, ""))}
              inputMode="numeric"
              autoFocus
            />
            <button className="btn btn-ghost" onClick={randomSeed} title="Random seed" type="button">
              🎲
            </button>
          </div>
        </label>

        <div className="modal-field">
          <span>Profile</span>
          <div className="profile-options">
            {config.profiles.map((p, i) => (
              <button
                key={p.id}
                type="button"
                className={`profile-card${i === profileIdx ? " on" : ""}`}
                onClick={() => setProfileIdx(i)}
              >
                <strong>{title(p.realistic)}</strong>
                <span>{p.label}</span>
              </button>
            ))}
          </div>
        </div>

        <button className="adv-toggle" type="button" onClick={() => setAdvanced((a) => !a)}>
          {advanced ? "▾" : "▸"} Advanced
        </button>
        {advanced && (
          <div className="modal-adv">
            <label className="modal-field">
              <span>Cells</span>
              <input
                value={cells}
                onChange={(e) => setCells(e.target.value.replace(/[^0-9]/g, ""))}
                placeholder={String(config.defaults.cells)}
                title={`${config.limits.min_cells}–${config.limits.max_cells}`}
              />
            </label>
            <label className="modal-field">
              <span>Years</span>
              <input
                value={years}
                onChange={(e) => setYears(e.target.value.replace(/[^0-9]/g, ""))}
                placeholder="∞"
              />
            </label>
          </div>
        )}

        <div className="modal-actions">
          {live && (
            <button className="btn" type="button" onClick={onClose}>
              Cancel
            </button>
          )}
          <button className="btn btn-go" type="button" onClick={submit}>
            Grow world
          </button>
        </div>
      </div>
    </div>
  );
}
