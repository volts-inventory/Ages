// The Life tab: ecology aggregates, trophic structure, and the notable-figures cast.

import { Bar, Card, Empty, Stat, StatGrid } from "../components/ui";
import type { FigureLine } from "../feed/types";
import { figureName, int, num } from "../lib/format";
import type { TabProps } from "./types";

const PROMINENCE_RANK: Record<string, number> = {
  epochal: 3,
  regional: 2,
  local: 1,
  none: 0,
};

function civLabel(i: number): string {
  return i >= 0 && i < 26 ? String.fromCharCode(65 + i) : String(i);
}

const TROPHIC_LABELS = ["Producers", "Herbivores", "Carnivores", "Apex"];

export function LifeTab({ rs }: TabProps) {
  // Ecology aggregates over the per-cell biosphere.
  let producerBiomass = 0;
  let heterotrophBiomass = 0;
  let inhabitedCells = 0;
  let standingPopulation = 0;
  // Trophic histogram: index 0..2 are producers/herbivores/carnivores, index 3 is apex (3+).
  const trophicBiomass = [0, 0, 0, 0];
  const trophicCount = [0, 0, 0, 0];

  for (const cell of rs.biosphere) {
    producerBiomass += cell.producer_biomass;
    heterotrophBiomass += cell.heterotroph_biomass;
    if (cell.slots.length > 0) inhabitedCells++;
    for (const slot of cell.slots) {
      standingPopulation += slot.population;
      const bucket = Math.min(3, Math.max(0, slot.trophic));
      trophicBiomass[bucket] += slot.biomass;
      trophicCount[bucket] += 1;
    }
  }

  const anyLife = inhabitedCells > 0 || producerBiomass > 0 || heterotrophBiomass > 0;
  const maxTrophic = Math.max(1, ...trophicBiomass);

  // Notable figures: live cast + retired count.
  const liveFigures = rs.figures.filter(
    (f): f is Extract<FigureLine, { kind: "Live" }> => f.kind === "Live",
  );
  const retiredCount = rs.figures.length - liveFigures.length;
  const sortedFigures = [...liveFigures].sort((a, b) => {
    const pr = (PROMINENCE_RANK[b.prominence] ?? 0) - (PROMINENCE_RANK[a.prominence] ?? 0);
    return pr !== 0 ? pr : a.promoted_at - b.promoted_at;
  });

  return (
    <div className="tab-grid">
      <Card title="Ecology" subtitle="Standing biosphere across all cells">
        {anyLife ? (
          <StatGrid>
            <Stat label="Producer biomass" value={num(producerBiomass)} />
            <Stat label="Heterotroph biomass" value={num(heterotrophBiomass)} />
            <Stat label="Inhabited cells" value={int(inhabitedCells)} />
            <Stat label="Standing population" value={num(standingPopulation)} />
          </StatGrid>
        ) : (
          <Empty>No life has emerged yet.</Empty>
        )}
      </Card>

      <Card title="Trophic structure" subtitle="Biomass by trophic level">
        {anyLife ? (
          <div className="bar-stack">
            {trophicBiomass.map((biomass, level) => (
              <Bar
                key={level}
                label={TROPHIC_LABELS[level] ?? `Trophic ${level}`}
                value={biomass}
                max={maxTrophic}
                tone={level === 0 ? "good" : level >= 3 ? "danger" : "accent"}
                caption={`${int(trophicCount[level])} lineages`}
              />
            ))}
          </div>
        ) : (
          <Empty>No trophic web yet.</Empty>
        )}
      </Card>

      <Card
        title="Notable figures"
        subtitle="The remembered cast"
        right={retiredCount > 0 ? <Stat label="retired" value={int(retiredCount)} /> : undefined}
        span
      >
        {sortedFigures.length > 0 ? (
          <table className="data-table">
            <thead>
              <tr>
                <th>Figure</th>
                <th>Civ</th>
                <th>Role</th>
                <th>Prominence</th>
                <th>Promoted</th>
              </tr>
            </thead>
            <tbody>
              {sortedFigures.map((f) => (
                <tr key={`${f.civ}-${f.content_key}-${f.promoted_at}`}>
                  <td>{figureName(f.content_key)}</td>
                  <td>{civLabel(f.civ)}</td>
                  <td>{prettyRole(f.role)}</td>
                  <td>
                    <span className={`badge badge-${prominenceTone(f.prominence)}`}>
                      {f.prominence}
                    </span>
                  </td>
                  <td>year {f.promoted_at.toLocaleString()}</td>
                </tr>
              ))}
            </tbody>
          </table>
        ) : (
          <Empty>No notable figures yet.</Empty>
        )}
      </Card>
    </div>
  );
}

function prettyRole(role: string): string {
  return role === "none" ? "—" : role[0].toUpperCase() + role.slice(1);
}

function prominenceTone(p: string): "muted" | "accent" | "danger" {
  switch (p) {
    case "epochal":
      return "danger";
    case "regional":
      return "accent";
    default:
      return "muted";
  }
}
