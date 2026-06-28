// The world map: an equirectangular canvas that places every cell at its true (lat, lon) centroid
// and colors it by the selected per-cell field. Redraws cheaply on each keyframe.

import { useEffect, useMemo, useRef, useState } from "react";
import type { Geometry } from "../feed/types";
import { rgbCss, type RGB } from "../lib/colormap";
import { extent } from "../lib/format";

export interface WorldMapProps {
  geometry: Geometry;
  values: number[];
  colormap: (t: number) => RGB;
  /** Optional fixed [min,max]; otherwise the per-frame extent of `values` is used. */
  domain?: [number, number];
  label: string;
  unit?: string;
}

const ASPECT = 0.5; // height / width (2:1 equirectangular)

export function WorldMap({ geometry, values, colormap, domain, label, unit }: WorldMapProps) {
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
    // Equatorial cell pitch in px: ~sqrt(2N) columns span the full 360° width.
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

  const [lo, hi] = domain ?? extent(values);

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const ctx = canvas.getContext("2d");
    if (!ctx) return;

    canvas.width = Math.round(width * dpr);
    canvas.height = Math.round(height * dpr);
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);

    // Ocean-dark backdrop.
    ctx.fillStyle = "#0a0d15";
    ctx.fillRect(0, 0, width, height);

    const n = geometry.n_cells;
    if (!n || values.length < n) return;

    const span = hi - lo;
    const { xs, ys, sz } = projected;

    for (let i = 0; i < n; i++) {
      const v = values[i];
      const t = span <= 0 ? 0.5 : (v - lo) / span;
      ctx.fillStyle = rgbCss(colormap(t));
      const s = Math.max(2, sz[i]);
      const half = s / 2;
      // Slight overdraw (+0.6px) closes hairline seams between adjacent cells.
      ctx.fillRect(xs[i] - half, ys[i] - half, s + 0.6, s + 0.6);
    }
  }, [geometry, values, colormap, projected, width, height, dpr, lo, hi]);

  return (
    <div className="map-wrap" ref={wrapRef}>
      <canvas ref={canvasRef} style={{ width, height }} className="map-canvas" />
      <div className="map-legend">
        <span className="map-legend-label">{label}</span>
        <span className="map-legend-bar" aria-hidden>
          {Array.from({ length: 24 }, (_, i) => (
            <span key={i} style={{ background: rgbCss(colormap(i / 23)) }} />
          ))}
        </span>
        <span className="map-legend-range">
          {fmt(lo)}{unit ? ` ${unit}` : ""} – {fmt(hi)}{unit ? ` ${unit}` : ""}
        </span>
      </div>
    </div>
  );
}

function fmt(v: number): string {
  if (!Number.isFinite(v)) return "—";
  if (Math.abs(v) >= 1000 || (Math.abs(v) < 0.01 && v !== 0)) return v.toExponential(1);
  return Number(v.toFixed(2)).toString();
}
