// The World tab: the map (with a selectable per-cell layer) plus at-a-glance planetary state.

import { useState } from "react";
import { WorldMap } from "../components/WorldMap";
import { Badge, Card, Empty, Stat, StatGrid } from "../components/ui";
import type { PerCellMapRenderLine } from "../feed/types";
import {
  density,
  growth,
  influence,
  mineral,
  terrain,
  thermal,
  type RGB,
} from "../lib/colormap";
import { kelvinToC, mean, num, prettyTag } from "../lib/format";
import type { TabProps } from "./types";

interface Layer {
  id: string;
  label: string;
  unit?: string;
  cmap: (t: number) => RGB;
  pick: (m: PerCellMapRenderLine) => number[];
  domain?: [number, number];
}

const LAYERS: Layer[] = [
  { id: "terrain", label: "Land & sea", cmap: terrain, pick: (m) => m.continental_area },
  { id: "temp", label: "Temperature", unit: "K", cmap: thermal, pick: (m) => m.surface_temp },
  { id: "gpp", label: "Productivity", cmap: growth, pick: (m) => m.gpp },
  { id: "pop", label: "Population", cmap: density, pick: (m) => m.population },
  { id: "mineral", label: "Minerals", cmap: mineral, pick: (m) => m.mineral_stocks },
  {
    id: "influence",
    label: "Civilization",
    cmap: influence,
    pick: (m) => m.influence_peak,
    domain: [0, 255],
  },
];

export function WorldTab({ rs, geometry }: TabProps) {
  const [layerId, setLayerId] = useState("terrain");
  const layer = LAYERS.find((l) => l.id === layerId) ?? LAYERS[0];
  const g = rs.global;

  return (
    <div className="world-layout">
      <Card
        title="World map"
        right={
          <div className="layer-tabs">
            {LAYERS.map((l) => (
              <button
                key={l.id}
                className={`chip${l.id === layerId ? " chip-on" : ""}`}
                onClick={() => setLayerId(l.id)}
              >
                {l.label}
              </button>
            ))}
          </div>
        }
        span
      >
        {geometry ? (
          <WorldMap
            geometry={geometry}
            values={layer.pick(rs.map)}
            colormap={layer.cmap}
            domain={layer.domain}
            label={layer.label}
            unit={layer.unit}
          />
        ) : (
          <Empty>Waiting for cell geometry…</Empty>
        )}
      </Card>

      <Card title="Planet at a glance">
        <StatGrid>
          <Stat label="Cells" value={g.n_cells.toLocaleString()} />
          <Stat label="Civilizations" value={g.n_civ} />
          <Stat label="Activity" value={num(g.activity)} hint="Dynamical-activity scalar [0,1]" />
          <Stat
            label="Mean surface"
            value={kelvinToC(mean(rs.map.surface_temp))}
            hint="Area-unweighted mean of per-cell surface temperature"
          />
        </StatGrid>

        <div className="mode-row">
          <Badge tone="accent">{prettyTag(g.tectonic_mode)}</Badge>
          <Badge tone={climateTone(g.climate_mode)}>{prettyTag(g.climate_mode)}</Badge>
          <Badge tone={g.dynamo_state === "on" ? "good" : "muted"}>
            Dynamo {g.dynamo_state}
          </Badge>
          {g.catastrophe_open && <Badge tone="danger">Catastrophe active</Badge>}
        </div>

        <StatGrid>
          <Stat label="Free O₂" value={num(g.atmosphere.free_oxygen)} />
          <Stat label="CO₂" value={num(g.atmosphere.atmospheric_co2)} />
          <Stat label="Volatiles" value={num(g.atmosphere.atmospheric_volatile)} />
          <Stat label="Pressure" value={num(g.atmosphere.mean_pressure)} />
        </StatGrid>
      </Card>
    </div>
  );
}

function climateTone(mode: string): "good" | "warn" | "danger" | "muted" {
  switch (mode) {
    case "temperate":
      return "good";
    case "snowball":
    case "runaway":
      return "danger";
    case "tide_locked":
      return "warn";
    default:
      return "muted";
  }
}
