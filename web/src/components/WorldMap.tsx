// The world map: an equirectangular top-down canvas that places every cell at its true (lat, lon)
// centroid and colors it via the active layer's `colorAt`. Redraws cheaply on each keyframe.

import { useEffect, useMemo, useRef, useState } from "react";
import type { Geometry } from "../feed/types";
import { rgbCss } from "../lib/colormap";
import type { MapLayer } from "../lib/mapLayer";

export interface WorldMapProps {
  geometry: Geometry;
  layer: MapLayer;
}

const ASPECT = 0.5; // height / width (2:1 equirectangular)

export function WorldMap({ geometry, layer }: WorldMapProps) {
  const wrapRef = useRef<HTMLDivElement>(null);
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const [width, setWidth] = useState(640);

  // Track the container width so the canvas fills it responsively.
  useEffect(() => {
    const el = wrapRef.current;
    if (!el) return;
    const ro = new ResizeObserver((entries) => {
      const w = entries[0]?.contentRect.width;
      if (w) setWidth(Math.max(240, Math.floor(w)));
    });
    ro.observe(el);
    return () => ro.disconnect();
  }, []);

  const height = Math.round(width * ASPECT);

  // Projected pixel positions + a per-cell size factor (recomputed only when geometry/size changes).
  // The equal-area tessellation packs cells in latitude bands of equal cos(lat) extent, so on an
  // equirectangular canvas equatorial cells are small and polar cells span more pixels in BOTH axes
  // (∝ 1/cos lat). Sizing each cell by that factor lets them tile seamlessly instead of gapping at
  // the poles.
  const projected = useMemo(() => {
    const n = geometry.n_cells;
    const xs = new Float32Array(n);
    const ys = new Float32Array(n);
    const sz = new Float32Array(n);
    const base = (1.25 * width) / Math.sqrt(Math.max(1, 2 * n));
    for (let i = 0; i < n; i++) {
      const lon = geometry.lon[i];
      const lat = geometry.lat[i];
      xs[i] = ((lon + 180) / 360) * width;
      ys[i] = ((90 - lat) / 180) * height;
      const cos = Math.cos((lat * Math.PI) / 180);
      sz[i] = Math.min(40, base / Math.max(0.12, cos));
    }
    return { xs, ys, sz };
  }, [geometry, width, height]);

  const dpr = typeof window !== "undefined" ? window.devicePixelRatio || 1 : 1;

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const ctx = canvas.getContext("2d");
    if (!ctx) return;

    canvas.width = Math.round(width * dpr);
    canvas.height = Math.round(height * dpr);
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);

    // Deep-space backdrop behind the disc of cells.
    ctx.fillStyle = "#070a11";
    ctx.fillRect(0, 0, width, height);

    const n = geometry.n_cells;
    if (!n) return;
    const { xs, ys, sz } = projected;

    for (let i = 0; i < n; i++) {
      ctx.fillStyle = rgbCss(layer.colorAt(i));
      const s = Math.max(2, sz[i]);
      const half = s / 2;
      // Slight overdraw (+0.6px) closes hairline seams between adjacent cells.
      ctx.fillRect(xs[i] - half, ys[i] - half, s + 0.6, s + 0.6);
    }
  }, [geometry, layer, projected, width, height, dpr]);

  return (
    <div className="map-wrap" ref={wrapRef}>
      <canvas ref={canvasRef} style={{ width, height }} className="map-canvas" />
      <MapLegend layer={layer} />
    </div>
  );
}

function MapLegend({ layer }: { layer: MapLayer }) {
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
