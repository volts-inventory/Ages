// The World tab: the top-down surface map (with a selectable layer) plus at-a-glance planetary state.

import { useMemo, useState } from "react";
import { WorldMap } from "../components/WorldMap";
import { Badge, Card, Empty, Stat, StatGrid } from "../components/ui";
import { density, growth, influence, mineral, thermal } from "../lib/colormap";
import { mean, num, prettyTag } from "../lib/format";
import { fieldLayer, type MapLayer } from "../lib/mapLayer";
import { makeSurfaceLayer } from "../lib/surface";
import type { TabProps } from "./types";

export function WorldTab({ rs, geometry, header }: TabProps) {
  const [layerId, setLayerId] = useState("surface");
  const g = rs.global;

  // Build the selectable layers from the current keyframe. Surface is the composite biome + civ
  // overlay; the rest are single-field analytical views.
  const layers = useMemo<Array<{ id: string; layer: MapLayer }>>(() => {
    const m = rs.map;
    return [
      { id: "surface", layer: makeSurfaceLayer(m) },
      { id: "temp", layer: fieldLayer({ label: "Temperature", values: m.surface_temp, colormap: thermal }) },
      { id: "gpp", layer: fieldLayer({ label: "Productivity", values: m.gpp, colormap: growth }) },
      { id: "pop", layer: fieldLayer({ label: "Population", values: m.population, colormap: density }) },
      { id: "mineral", layer: fieldLayer({ label: "Minerals", values: m.mineral_stocks, colormap: mineral }) },
      {
        id: "civ",
        layer: fieldLayer({
          label: "Civilization influence",
          values: m.influence_peak,
          colormap: influence,
          domain: [0, 255],
        }),
      },
    ];
  }, [rs.map]);

  const active = layers.find((l) => l.id === layerId) ?? layers[0];

  return (
    <div className="world-layout">
      <Card
        title="World"
        right={
          <div className="layer-tabs">
            {layers.map((l) => (
              <button
                key={l.id}
                className={`chip${l.id === layerId ? " chip-on" : ""}`}
                onClick={() => setLayerId(l.id)}
              >
                {l.layer.label}
              </button>
            ))}
          </div>
        }
        span
      >
        {geometry ? (
          <WorldMap
            geometry={geometry}
            layer={active.layer}
            map={rs.map}
            terrain={active.id === "surface"}
            hydrosphere={g.hydrosphere}
            seed={Number(header?.seed ?? 0)}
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
            label="Mean warmth"
            value={num(mean(rs.map.surface_temp), 2)}
            hint="Model-internal surface-warmth index (relative, not Kelvin) — area-unweighted mean"
          />
        </StatGrid>

        <div className="mode-row">
          <Badge tone="good">{eraTitle(g.world_era)}</Badge>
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

// The world's peak developmental ERA (the civs-over-ages arc), as a player-facing "Age of ..." label.
function eraTitle(era: string): string {
  switch (era) {
    case "microbial":
      return "Microbial Era";
    case "complex":
      return "Age of Complex Life";
    case "cognitive":
      return "Age of Mind";
    case "civilized":
      return "Age of Civilization";
    case "industrial":
      return "Industrial Age";
    default:
      return "Lifeless World";
  }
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
