// The "grow a world" dialog: asks for the seed and the profile (and, under Advanced, grid size and
// run length) before starting a run. Profiles come from the backend `/api/config`, so the choices
// stay in sync with the kernel.

import { useEffect, useState } from "react";
import { fetchViability, type RunParams, type ServerConfig, type Viability } from "../api/client";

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
  // The live, closed-form verdict for the current seed (roadmap #14) — instant, no simulation.
  const [verdict, setVerdict] = useState<Viability | null>(null);
  const [rolling, setRolling] = useState(false);

  const realistic = !!(config.profiles[profileIdx] ?? config.profiles[0])?.realistic;
  const effectiveCells = cells ? Number(cells) : config.defaults.cells;

  // Probe the typed seed's viability (debounced) whenever seed / grid / profile changes.
  useEffect(() => {
    if (!open) return;
    const seedNum = Number(seed);
    if (!seed || Number.isNaN(seedNum)) {
      setVerdict(null);
      return;
    }
    const ctrl = new AbortController();
    const t = setTimeout(() => {
      fetchViability(seedNum, { cells: effectiveCells, realistic, signal: ctrl.signal })
        .then(setVerdict)
        .catch(() => {
          /* aborted or offline — leave the last verdict */
        });
    }, 200);
    return () => {
      clearTimeout(t);
      ctrl.abort();
    };
  }, [open, seed, effectiveCells, realistic]);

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

  // "Generate random (not provably doomed)": roll seeds and probe each closed-form, taking the first
  // that isn't provably doomed (roadmap #14). Under the every-world-civ profile the first roll always
  // passes; under Realistic (~75% doomed) it retries. Honest: this is a filtered RANDOM draw, not a
  // curated "good" seed — it only rules out the provably-hopeless, it never predicts life or civ.
  const rollRandom = async () => {
    setRolling(true);
    try {
      let last = 0;
      for (let i = 0; i < 40; i++) {
        last = Math.floor(Math.random() * 1_000_000);
        try {
          const v = await fetchViability(last, { cells: effectiveCells, realistic });
          if (v.viable) {
            setSeed(String(last));
            setVerdict(v);
            return;
          }
        } catch {
          // Offline / probe failed — fall back to a bare random roll (the WS run still validates).
          setSeed(String(last));
          return;
        }
      }
      setSeed(String(last)); // gave up finding a viable one (rare) — take the last roll honestly
    } finally {
      setRolling(false);
    }
  };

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
            <button
              className="btn btn-ghost"
              onClick={rollRandom}
              disabled={rolling}
              title="Generate a random seed that isn't provably doomed"
              type="button"
            >
              {rolling ? "…" : "🎲"}
            </button>
          </div>
          {verdict && (
            <div
              className={`seed-verdict ${verdict.viable ? "ok" : "doomed"}`}
              title={
                verdict.viable
                  ? "Not provably doomed — a necessary condition for life/civ, not a guarantee"
                  : verdict.reason
              }
            >
              {verdict.viable
                ? `✓ viable — baseline luminosity ${verdict.world_lum.toFixed(2)} (not provably doomed)`
                : `✕ ${verdict.reason ?? "provably doomed"}`}
            </div>
          )}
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
