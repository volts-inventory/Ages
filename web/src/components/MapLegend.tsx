// The map legend: a colormap ramp (single-field layers) or category swatches (the Surface layer).
// Shared by the flat map and the 3D globe.

import { rgbCss } from "../lib/colormap";
import type { MapLayer } from "../lib/mapLayer";

export function MapLegend({ layer }: { layer: MapLayer }) {
  const { legend } = layer;
  return (
    <div className="map-legend">
      <span className="map-legend-label">{layer.label}</span>
      {legend.kind === "ramp" ? (
        <>
          <span className="map-legend-bar" aria-hidden>
            {Array.from({ length: 24 }, (_, i) => (
              <span key={i} style={{ background: rgbCss(legend.colormap(i / 23)) }} />
            ))}
          </span>
          <span className="map-legend-range">
            {fmt(legend.lo)}
            {legend.unit ? ` ${legend.unit}` : ""} – {fmt(legend.hi)}
            {legend.unit ? ` ${legend.unit}` : ""}
          </span>
        </>
      ) : (
        <span className="map-legend-swatches">
          {legend.items.map((it) => (
            <span key={it.label} className="map-swatch">
              <span className="map-swatch-dot" style={{ background: rgbCss(it.color) }} />
              {it.label}
            </span>
          ))}
        </span>
      )}
    </div>
  );
}

function fmt(v: number): string {
  if (!Number.isFinite(v)) return "—";
  if (Math.abs(v) >= 1000 || (Math.abs(v) < 0.01 && v !== 0)) return v.toExponential(1);
  return Number(v.toFixed(2)).toString();
}
