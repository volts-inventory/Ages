// The Technology tab: tooling reach and realized capabilities across civilizations.

import { Badge, Bar, Card, Empty, Stat, StatGrid } from "../components/ui";
import type { CivBandTag, CivRenderLine } from "../feed/types";
import { popcount } from "../lib/format";
import type { TabProps } from "./types";

const BANDS: CivBandTag[] = ["none", "nascent", "developed", "advanced"];

/** Civ label by index: A, B, C… */
function civLabel(i: number): string {
  return String.fromCharCode(65 + i);
}

/** Map a complexity band to a Badge tone (none muted → advanced good). */
function bandTone(band: CivBandTag): "muted" | "accent" | "good" {
  switch (band) {
    case "nascent":
      return "accent";
    case "developed":
    case "advanced":
      return "good";
    default:
      return "muted";
  }
}

/** Average the per-civ complexity bands (0..3) and snap back to the nearest band name. */
function meanBand(civs: CivRenderLine[]): CivBandTag {
  if (!civs.length) return "none";
  let sum = 0;
  for (const c of civs) sum += BANDS.indexOf(c.state.complexity);
  const idx = Math.round(sum / civs.length);
  return BANDS[Math.max(0, Math.min(BANDS.length - 1, idx))];
}

/** First up-to-`max` capability bits of a civ, as booleans (LSB-first across words). */
function capabilityBits(words: number[], max: number): boolean[] {
  const bits: boolean[] = [];
  for (const w of words) {
    const halves = [w >>> 0, Math.floor(w / 0x100000000) >>> 0];
    for (const half of halves) {
      for (let b = 0; b < 32; b++) {
        if (bits.length >= max) return bits;
        bits.push((half & (1 << b)) !== 0);
      }
    }
  }
  return bits;
}

export function TechnologyTab({ rs }: TabProps) {
  const civs = rs.civs;

  if (!civs.length) {
    return (
      <div className="tab-grid">
        <Card title="Technology">
          <Empty>No civilizations have developed tools yet.</Empty>
        </Card>
      </div>
    );
  }

  const withTools = civs.filter((c) => c.tool_count > 0).length;
  const maxTools = civs.reduce((m, c) => Math.max(m, c.tool_count), 0);
  const civSummedTools = civs.reduce((s, c) => s + popcount(c.capability), 0);

  // Civ indices sorted by tool_count descending (stable on the original order).
  const ranked = civs
    .map((c, i) => ({ civ: c, i }))
    .sort((a, b) => b.civ.tool_count - a.civ.tool_count);

  const topSpread = ranked.slice(0, 6);

  return (
    <div className="tab-grid">
      <Card title="Overview">
        <StatGrid>
          <Stat label="civs with tools" value={withTools} />
          <Stat label="most advanced" value={maxTools} hint="Maximum tool_count across civs" />
          <Stat
            label="tools realized (civ-summed)"
            value={civSummedTools}
            hint="Sum of realized capability bits per civ; double counts tools shared across civs"
          />
          <Stat label="mean complexity" value={meanBand(civs)} />
        </StatGrid>
      </Card>

      <Card title="Tooling leaderboard">
        <table className="data-table">
          <thead>
            <tr>
              <th>Civ</th>
              <th>Tools</th>
              <th>Complexity</th>
              <th>Institutions</th>
              <th>Reach</th>
            </tr>
          </thead>
          <tbody>
            {ranked.map(({ civ, i }) => (
              <tr key={i}>
                <td>{civLabel(i)}</td>
                <td>{civ.tool_count}</td>
                <td>
                  <Badge tone={bandTone(civ.state.complexity)}>{civ.state.complexity}</Badge>
                </td>
                <td>
                  <Badge>{civ.state.institutions}</Badge>
                </td>
                <td>
                  <Bar value={civ.tool_count} max={maxTools} tone="accent" />
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </Card>

      <Card title="Capability spread" subtitle="First 64 capability bits of the top civs">
        {topSpread.map(({ civ, i }) => {
          const bits = capabilityBits(civ.capability, 64);
          return (
            <div key={i} className="bar-row">
              <span className="bar-label">
                {civLabel(i)} · {civ.tool_count}
              </span>
              <span style={{ display: "flex", flexWrap: "wrap", gap: 2 }}>
                {bits.map((on, b) => (
                  <span
                    key={b}
                    style={{
                      width: 8,
                      height: 8,
                      borderRadius: 2,
                      background: on ? "currentColor" : "transparent",
                      border: "1px solid currentColor",
                      opacity: on ? 0.85 : 0.25,
                    }}
                  />
                ))}
              </span>
            </div>
          );
        })}
      </Card>
    </div>
  );
}
