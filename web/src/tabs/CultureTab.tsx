// The Culture tab: belief, culture, and diplomacy across the civilizations on the planet.

import { Badge, Card, Empty } from "../components/ui";
import type { BeliefDescriptorLine } from "../feed/types";
import { extent, int } from "../lib/format";
import type { TabProps } from "./types";

/** Civ labels are positional: index 0 -> "A", 1 -> "B", … */
function civLabel(i: number): string {
  return String.fromCharCode(65 + i);
}

type LevelTone = "muted" | "accent" | "warn" | "danger";

/** Both dogmatism and cultural_distance share the none/low/moderate/high ordinal. */
function levelTone(level: BeliefDescriptorLine["dogmatism"]): LevelTone {
  switch (level) {
    case "none":
      return "muted";
    case "low":
      return "accent";
    case "moderate":
      return "warn";
    case "high":
      return "danger";
  }
}

/** A compact inline sparkline over a worldview's per-component levels. */
function WorldviewSpark({ worldview, max }: { worldview: number[]; max: number }) {
  if (!worldview.length) return <span className="bar-caption">—</span>;
  return (
    <span style={{ display: "inline-flex", alignItems: "flex-end", gap: 1, height: 16 }}>
      {worldview.map((v, i) => {
        const t = max > 0 ? v / max : 0;
        return (
          <span
            key={i}
            style={{
              display: "inline-block",
              width: 3,
              height: `${Math.max(2, t * 16)}px`,
              background: "var(--accent, #78a0f0)",
              opacity: 0.35 + 0.65 * t,
            }}
          />
        );
      })}
    </span>
  );
}

const MATRIX_CAP = 16;

export function CultureTab({ rs }: TabProps) {
  const civs = rs.civs;

  if (!civs.length) {
    return (
      <div className="tab-grid">
        <Card title="Cultures">
          <Empty>No cultures have formed yet.</Empty>
        </Card>
      </div>
    );
  }

  const nCiv = civs.length;

  // Worldview max across all civs, for a shared sparkline scale.
  let maxWorldview = 0;
  for (const c of civs) {
    const [, hi] = extent(c.belief.worldview);
    if (hi > maxWorldview) maxWorldview = hi;
  }

  // Religion distribution (excluding 0 == secular).
  const religionCounts = new Map<number, number>();
  for (const c of civs) {
    const r = c.belief.religion;
    if (r !== 0) religionCounts.set(r, (religionCounts.get(r) ?? 0) + 1);
  }
  const religions = [...religionCounts.entries()].sort((a, b) => a[0] - b[0]);

  // Diplomacy matrix bounds.
  const rel = rs.standing_relations;
  const matrixOk = rel.length >= nCiv * nCiv;
  const shown = Math.min(nCiv, MATRIX_CAP);
  const truncated = nCiv > MATRIX_CAP;
  const maxStance = matrixOk ? extent(rel)[1] : 0;

  return (
    <div className="tab-grid">
      <Card title="Belief" subtitle={`${int(nCiv)} cultures`}>
        <table className="data-table">
          <thead>
            <tr>
              <th>Civ</th>
              <th>Dogmatism</th>
              <th>Cultural distance</th>
              <th>Religion</th>
              <th>Worldview</th>
            </tr>
          </thead>
          <tbody>
            {civs.map((c, i) => {
              const b = c.belief;
              return (
                <tr key={i}>
                  <td>{civLabel(i)}</td>
                  <td>
                    <Badge tone={levelTone(b.dogmatism)}>{b.dogmatism}</Badge>
                  </td>
                  <td>
                    <Badge tone={levelTone(b.cultural_distance)}>{b.cultural_distance}</Badge>
                  </td>
                  <td>{b.religion === 0 ? "secular" : `Religion #${b.religion}`}</td>
                  <td>
                    <WorldviewSpark worldview={b.worldview} max={maxWorldview} />
                  </td>
                </tr>
              );
            })}
          </tbody>
        </table>
      </Card>

      <Card
        title="Diplomacy"
        subtitle="Stance held by row civ toward column civ"
        span
      >
        {!matrixOk ? (
          <Empty>No diplomatic relations recorded yet.</Empty>
        ) : (
          <>
            <div
              style={{
                display: "grid",
                gridTemplateColumns: `auto repeat(${shown}, 1fr)`,
                gap: 2,
                maxWidth: "100%",
              }}
            >
              <div />
              {Array.from({ length: shown }, (_, b) => (
                <div
                  key={`col-${b}`}
                  className="bar-caption"
                  style={{ textAlign: "center" }}
                >
                  {civLabel(b)}
                </div>
              ))}
              {Array.from({ length: shown }, (_, a) => (
                <Fragment key={`row-${a}`}>
                  <div className="bar-caption" style={{ paddingRight: 6 }}>
                    {civLabel(a)}
                  </div>
                  {Array.from({ length: shown }, (_, b) => {
                    if (a === b) {
                      return (
                        <div
                          key={`cell-${a}-${b}`}
                          style={{
                            aspectRatio: "1 / 1",
                            background: "var(--muted-bg, rgba(255,255,255,0.04))",
                            borderRadius: 2,
                          }}
                        />
                      );
                    }
                    const v = rel[a * nCiv + b];
                    const t = maxStance > 0 ? v / maxStance : 0;
                    return (
                      <div
                        key={`cell-${a}-${b}`}
                        title={`${civLabel(a)} → ${civLabel(b)}: ${v}`}
                        style={{
                          aspectRatio: "1 / 1",
                          background: `rgba(120,160,240, ${0.08 + 0.92 * t})`,
                          borderRadius: 2,
                        }}
                      />
                    );
                  })}
                </Fragment>
              ))}
            </div>
            {truncated && (
              <p className="bar-caption">
                Showing the first {MATRIX_CAP} of {int(nCiv)} civilizations.
              </p>
            )}
          </>
        )}
      </Card>

      <Card title="Religions">
        {religions.length === 0 ? (
          <Empty>All cultures are secular.</Empty>
        ) : (
          <ul className="data-list">
            {religions.map(([id, count]) => (
              <li key={id}>
                Religion #{id} — {int(count)} {count === 1 ? "civ" : "civs"}
              </li>
            ))}
          </ul>
        )}
      </Card>
    </div>
  );
}

import { Fragment } from "react";
