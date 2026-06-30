// The Planet tab: the planet card — physical, atmospheric, and climate/interior state at a glance.

import { Badge, Card, Stat, StatGrid } from "../components/ui";
import { extent, mean, num, prettyTag } from "../lib/format";
import type { TabProps } from "./types";

export function PlanetTab({ rs, header }: TabProps) {
  const g = rs.global;
  const card = g.planet_card;
  const atm = g.atmosphere;

  const landFraction = rs.map.continental_area.length
    ? rs.map.continental_area.filter((a) => a > 0).length / rs.map.continental_area.length
    : 0;
  const [seaLo, seaHi] = extent(rs.map.sea_level);

  return (
    <div className="tab-grid">
      <Card
        title="Planet card"
        subtitle={header ? `seed ${header.seed.toLocaleString()}` : undefined}
        right={!card.modeled ? <Badge tone="warn">unmodeled</Badge> : undefined}
      >
        <StatGrid>
          <Stat
            label="Radius"
            value={header ? `${num(header.planet_radius)} m` : "—"}
            hint="Planet radius from the run header"
          />
          <Stat label="Day length" value={`${num(card.day_length)} h`} />
          <Stat label="Year" value={`${num(card.orbital_period)} d`} hint="Orbital period" />
          <Stat label="Axial tilt" value={`${num(card.axial_obliquity_deg)}°`} />
          <Stat label="Moons" value={card.moon_count} />
          <Stat label="Cells" value={g.n_cells.toLocaleString()} />
        </StatGrid>
      </Card>

      <Card title="Climate & interior">
        <div className="mode-row">
          <Badge tone="accent">{prettyTag(g.tectonic_mode)}</Badge>
          <Badge tone={climateTone(g.climate_mode)}>{prettyTag(g.climate_mode)}</Badge>
          <Badge tone={g.dynamo_state === "on" ? "good" : "muted"}>Dynamo {g.dynamo_state}</Badge>
          {g.catastrophe_open && <Badge tone="danger">Catastrophe active</Badge>}
        </div>

        <StatGrid>
          <Stat
            label="Activity"
            value={num(g.activity)}
            hint="Dynamical-activity scalar [0,1]"
          />
          <Stat
            label="Mean warmth"
            value={num(mean(rs.map.surface_temp), 2)}
            hint="Model-internal surface-warmth index (relative, not Kelvin) — area-unweighted mean"
          />
          <Stat
            label="Mean albedo"
            value={num(mean(rs.map.albedo))}
            hint="Area-unweighted mean of per-cell albedo"
          />
          <Stat
            label="Land fraction"
            value={`${num(landFraction * 100, 1)}%`}
            hint="Fraction of cells with continental area > 0"
          />
        </StatGrid>
      </Card>

      <Card title="Atmosphere" subtitle="unitless levels — absolute scale unknown">
        <StatGrid>
          <Stat label="Free O₂" value={num(atm.free_oxygen)} />
          <Stat label="CO₂" value={num(atm.atmospheric_co2)} />
          <Stat label="Volatiles" value={num(atm.atmospheric_volatile)} />
          <Stat label="Mean pressure" value={num(atm.mean_pressure)} />
          <Stat
            label="Sea level"
            value={seaLo === seaHi ? num(seaLo) : `${num(seaLo)} – ${num(seaHi)}`}
            hint="Per-cell sea-level extent"
          />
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
