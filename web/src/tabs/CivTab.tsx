// The Civilizations tab: a master/detail view over every civ in the snapshot — a sortable list on
// one side, a detail panel of the selected civ's development, scalars, and collapse posture.

import { useState } from "react";
import { Badge, Bar, Card, Empty, Stat, StatGrid } from "../components/ui";
import type {
  CivBandTag,
  CivPhaseTag,
  CivRenderLine,
} from "../feed/types";
import { UNFOUNDED_TICK } from "../feed/types";
import { num, prettyTag } from "../lib/format";
import type { TabProps } from "./types";

/** Label a civ by its original index: A, B, C… then the raw number past 26. */
function civLabel(i: number): string {
  return i < 26 ? String.fromCharCode(65 + i) : String(i);
}

function phaseTone(phase: CivPhaseTag): "accent" | "good" | "danger" | "muted" {
  switch (phase) {
    case "rising":
      return "accent";
    case "mature":
      return "good";
    case "collapsing":
      return "danger";
    case "succeeded":
    case "dormant":
      return "muted";
  }
}

const BAND_LEVEL: Record<CivBandTag, number> = {
  none: 0,
  nascent: 1,
  developed: 2,
  advanced: 3,
};

function severityTone(
  severity: CivRenderLine["collapse"]["severity"],
): "good" | "muted" | "warn" | "danger" {
  switch (severity) {
    case "none":
      return "good";
    case "mild":
      return "muted";
    case "moderate":
      return "warn";
    case "severe":
      return "danger";
  }
}

function bandBar(label: string, band: CivBandTag) {
  return (
    <Bar
      label={label}
      value={BAND_LEVEL[band]}
      max={3}
      tone="accent"
      caption={prettyTag(band)}
    />
  );
}

export function CivTab({ rs }: TabProps) {
  const [selected, setSelected] = useState(0);

  if (rs.civs.length === 0) {
    return (
      <div className="tab-grid">
        <Card title="Civilizations">
          <Empty>No civilizations have arisen yet.</Empty>
        </Card>
      </div>
    );
  }

  // Display order is population-descending, but each row carries its original index for
  // labels and selection so A/B/C stay stable regardless of sort.
  const order = rs.civs
    .map((civ, index) => ({ civ, index }))
    .sort((a, b) => b.civ.population - a.civ.population);

  const sel = Math.min(selected, rs.civs.length - 1);
  const civ = rs.civs[sel];
  const state = civ.state;
  const collapse = civ.collapse;
  const founded = state.founding_tick === UNFOUNDED_TICK;

  return (
    <div className="tab-grid">
      <Card title="Civilizations" subtitle={`${rs.civs.length} tracked`}>
        <table className="data-table">
          <thead>
            <tr>
              <th>Civ</th>
              <th>Phase</th>
              <th>Population</th>
              <th>Cells</th>
              <th>Tools</th>
              <th>Wars</th>
            </tr>
          </thead>
          <tbody>
            {order.map(({ civ: row, index }) => (
              <tr
                key={index}
                className={index === sel ? "row-on" : undefined}
                onClick={() => setSelected(index)}
              >
                <td>{civLabel(index)}</td>
                <td>
                  <Badge tone={phaseTone(row.state.phase)}>
                    {prettyTag(row.state.phase)}
                  </Badge>
                </td>
                <td>{num(row.population)}</td>
                <td>{row.claimed_cell_count}</td>
                <td>{row.tool_count}</td>
                <td>{row.at_war_with?.length ? row.at_war_with.map(civLabel).join(" ") : "—"}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </Card>

      <Card
        title={`Civilization ${civLabel(sel)}`}
        right={
          <Badge tone={phaseTone(state.phase)}>{prettyTag(state.phase)}</Badge>
        }
      >
        <StatGrid>
          <Stat label="Population" value={num(civ.population)} />
          <Stat label="Claimed cells" value={civ.claimed_cell_count} />
          <Stat label="Tools" value={civ.tool_count} />
          <Stat label="Influence" value={state.influence_level} />
          <Stat
            label="Founded"
            value={founded ? "—" : state.founding_tick.toLocaleString("en-US")}
          />
        </StatGrid>

        <div className="bar-stack">
          {bandBar("Institutions", state.institutions)}
          {civ.cohesion === undefined ? (
            bandBar("Cohesion", state.cohesion)
          ) : (
            <Bar
              label="Cohesion"
              value={civ.cohesion}
              max={1}
              tone={civ.cohesion < 0.35 ? "warn" : "accent"}
              caption={`${num(civ.cohesion)} · ${prettyTag(state.cohesion)}`}
            />
          )}
          {bandBar("Complexity", state.complexity)}
        </div>

        {(civ.parent != null || (civ.at_war_with?.length ?? 0) > 0) && (
          <div className="mode-row">
            {civ.parent != null && (
              <button
                className="chip"
                title="The civilization this one broke away from"
                onClick={() => setSelected(civ.parent!)}
              >
                Broke away from {civLabel(civ.parent)}
              </button>
            )}
            {(civ.at_war_with ?? []).map((foe) => (
              <button
                key={foe}
                className="chip"
                title="Currently at war"
                onClick={() => setSelected(foe)}
              >
                At war with {civLabel(foe)}
              </button>
            ))}
          </div>
        )}

        <div className="mode-row">
          <Badge tone="muted">Surplus {prettyTag(state.surplus_reserve)}</Badge>
          <Badge tone="muted">Life {prettyTag(state.life_expectancy)}</Badge>
        </div>
      </Card>

      <Card title="Collapse posture">
        <div className="mode-row">
          <Badge tone={severityTone(collapse.severity)}>
            Severity {prettyTag(collapse.severity)}
          </Badge>
        </div>
        <StatGrid>
          <Stat label="Survivors" value={prettyTag(collapse.survivor_fraction)} />
          <Stat label="Final population" value={prettyTag(collapse.final_population)} />
        </StatGrid>
        {(() => {
          const ranked = collapse.pressures.filter((p) => p !== "none");
          return ranked.length === 0 ? (
            <Empty>No collapse pressures recorded.</Empty>
          ) : (
            <div className="mode-row">
              {ranked.map((p, i) => (
                <span key={p}>
                  <Badge tone={i === 0 ? "danger" : "warn"}>{prettyTag(p)}</Badge>
                </span>
              ))}
            </div>
          );
        })()}
      </Card>
    </div>
  );
}
