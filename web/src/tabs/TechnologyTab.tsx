// The Technology tab: tooling reach and realized capabilities across civilizations.

import { Badge, Bar, Card, Empty, Stat, StatGrid } from "../components/ui";
import { capabilityKind, capabilityName, listCapabilityBits } from "../feed/capabilityNames";
import { civLineage, lineage } from "../feed/lineages";
import type { CivBandTag, CivRenderLine } from "../feed/types";
import { popcount } from "../lib/format";
import type { TabProps } from "./types";

const BANDS: CivBandTag[] = ["none", "nascent", "developed", "advanced"];

/** Civ label by index, spreadsheet-style so it never overflows past 'Z' into garbage glyphs:
 *  0→A … 25→Z, 26→AA, 27→AB, … (base-26 bijective). Supports the full CIV_CEILING (128). */
function civLabel(i: number): string {
  let n = i;
  let s = "";
  do {
    s = String.fromCharCode(65 + (n % 26)) + s;
    n = Math.floor(n / 26) - 1;
  } while (n >= 0);
  return s;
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


export function TechnologyTab({ rs, lineage: selection = "auto" }: TabProps) {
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

      <Card
        title="Realized capabilities"
        subtitle="Each tag renders an emergent capability bit (law-kind × depth × channel — the kernel fact) in the civ's lineage vocabulary; hover a tag for the underlying law"
      >
        {topSpread.every(({ civ }) => civ.tool_count === 0) ? (
          <Empty>No civilization has realized a capability yet.</Empty>
        ) : (
          topSpread.map(({ civ, i }) => {
            const bits = listCapabilityBits(civ.capability);
            const lin = civLineage(selection, bits);
            const road = lineage(lin);
            return (
              <div key={i} className="cap-row">
                <span className="cap-civ">
                  {civLabel(i)} · {civ.tool_count}
                  {bits.length > 0 && (
                    <Badge
                      tone={lin === "terran" ? "muted" : "accent"}
                      title={
                        selection === "auto"
                          ? `Classified from its realized bits (dominant law-form × the sense-parity of its bound channels): ${road.blurb}`
                          : `Vocabulary forced to ${road.label}: ${road.blurb}`
                      }
                    >
                      {road.road}
                    </Badge>
                  )}
                </span>
                <span className="cap-tags">
                  {bits.length === 0 ? (
                    <span className="cap-none">—</span>
                  ) : (
                    bits.map((b) => (
                      <span
                        key={b}
                        className="cap-tag"
                        title={`capability bit ${b}: rests on ${capabilityKind(b, lin)} — named in the ${road.label} vocabulary`}
                      >
                        {capabilityName(b, lin)}
                      </span>
                    ))
                  )}
                </span>
              </div>
            );
          })
        )}
      </Card>
    </div>
  );
}
