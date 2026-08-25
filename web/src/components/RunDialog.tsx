// The "grow a world" dialog: asks for the seed (and, under Advanced, grid size and run length) before
// starting a run. Worlds run the sole rare-emergence census, so there's no mode to pick — the dialog
// helps you find a seed that isn't provably doomed (closed-form) or draw a scanned "good" one (#14).

import { useEffect, useState } from "react";
import {
  fetchCoverage,
  fetchGoodSeeds,
  fetchViability,
  type Coverage,
  type RunParams,
  type ServerConfig,
  type Viability,
} from "../api/client";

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
  const [cells, setCells] = useState("");
  const [years, setYears] = useState("");
  const [nonEarthSolvents, setNonEarthSolvents] = useState(false);
  const [advanced, setAdvanced] = useState(false);
  // The live, closed-form verdict for the current seed (roadmap #14) — instant, no simulation.
  const [verdict, setVerdict] = useState<Viability | null>(null);
  const [rolling, setRolling] = useState(false);
  // Seed-scan DB coverage (roadmap #14) — how many seeds the background scan has classified.
  const [coverage, setCoverage] = useState<Coverage | null>(null);
  const [drawing, setDrawing] = useState(false);
  const [drawMsg, setDrawMsg] = useState<string | null>(null);

  const effectiveCells = cells ? Number(cells) : config.defaults.cells;

  // Load the scan coverage when the dialog opens (drives the "Generate good" availability + label).
  useEffect(() => {
    if (!open) return;
    const ctrl = new AbortController();
    fetchCoverage(ctrl.signal)
      .then(setCoverage)
      .catch(() => setCoverage(null));
    return () => ctrl.abort();
  }, [open]);

  // "Generate good": draw a scanned seed at the requested tier from the DB and pick one at random.
  // Honest: this is a SELECTED census sample (64-cell grid), not a guarantee at your chosen grid.
  const generateGood = async (tier: "civ" | "life") => {
    setDrawing(true);
    setDrawMsg(null);
    try {
      const res = await fetchGoodSeeds(tier, { limit: 128 });
      if (res.seeds.length === 0) {
        setDrawMsg(
          res.scanned === 0
            ? "No seeds scanned yet — run a scan to build the catalog."
            : `No ${tier === "civ" ? "civilization" : "life-bearing"} seeds found in ${res.scanned} scanned.`,
        );
        return;
      }
      const pick = res.seeds[Math.floor(Math.random() * res.seeds.length)];
      setSeed(String(pick.seed));
    } catch {
      setDrawMsg("Could not reach the seed catalog.");
    } finally {
      setDrawing(false);
    }
  };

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
      fetchViability(seedNum, { cells: effectiveCells, signal: ctrl.signal })
        .then(setVerdict)
        .catch(() => {
          /* aborted or offline — leave the last verdict */
        });
    }, 200);
    return () => {
      clearTimeout(t);
      ctrl.abort();
    };
  }, [open, seed, effectiveCells]);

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
  }, [open, live, seed, cells, years]);

  if (!open) return null;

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
      nonEarthSolvents,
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
          const v = await fetchViability(last, { cells: effectiveCells });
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
          Give it a number and watch its whole deep-time history unfold — from genesis to whatever life,
          if any, it manages to raise.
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
              {verdict.db_tier && (
                <span className="seed-known" title="This seed's outcome in the 64-cell census scan (a prior; your grid may differ)">
                  {" · "}
                  scanned: {verdict.db_tier === "civ" ? "grew a civilization" : verdict.db_tier}
                </span>
              )}
            </div>
          )}
        </label>

        <p className="modal-note">
          Worlds run the realistic rare-emergence census: life and civilizations are the exception, not
          the rule — most seeds stay lifeless. Roll for one that isn't provably doomed, draw a scanned
          "good" seed, or bring your own.
        </p>

        <div className="seed-generators">
          <button
            className="btn btn-ghost"
            type="button"
            onClick={() => generateGood("civ")}
            disabled={drawing}
            title="Draw a seed that grew a civilization in the census scan"
          >
            Generate good (civ)
          </button>
          <button
            className="btn btn-ghost"
            type="button"
            onClick={() => generateGood("life")}
            disabled={drawing}
            title="Draw a seed that bore life in the census scan"
          >
            Generate good (life)
          </button>
          {coverage != null && (
            <span className="scan-coverage" title={`Scanned at the ${coverage.scan_cells}-cell census grid`}>
              catalog: {coverage.scanned.toLocaleString()} scanned · {coverage.life.toLocaleString()} life ·{" "}
              {coverage.civ.toLocaleString()} civ
            </span>
          )}
        </div>
        {drawMsg && <p className="draw-msg">{drawMsg}</p>}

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
            <label className="modal-field modal-check" title="Seed a non-water solvent identity so life is graded under alien solvent chemistry (a genuinely different, and harsher, biology). Off ⇒ the water-tuned default.">
              <span>Non-Earth solvents</span>
              <input
                type="checkbox"
                checked={nonEarthSolvents}
                onChange={(e) => setNonEarthSolvents(e.target.checked)}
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
