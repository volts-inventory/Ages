// The world map: a clean political/cartographic view. Per-cell fields are rendered into a high-res
// field (crisp Voronoi fill with stroked coastlines + national borders + a coastal-shelf glow — see
// lib/worldpaint) and supersampled down to the display canvas, then nation labels are drawn over the
// top in a serif face. The analytical layers reuse the same crisp fill coloured by their colormap.
// Pure Canvas2D — no GPU.

import { useEffect, useMemo, useRef, useState } from "react";
import type { Geometry, PerCellMapRenderLine } from "../feed/types";
import type { MapLayer } from "../lib/mapLayer";
import type { Legend } from "../lib/mapLayer";
import { FH, FW, renderField, surfaceLegend } from "../lib/worldpaint";
import { MapLegend } from "./MapLegend";

export interface WorldMapProps {
  geometry: Geometry;
  layer: MapLayer;
  map: PerCellMapRenderLine;
  /** Surface view ⇒ coastlines, nation colours + borders + labels; otherwise the layer colormap. */
  terrain: boolean;
  /** The world's liquid-water budget (kernel quantity) — sets the ocean waterline. */
  hydrosphere: number;
  /** The world seed — drives the client-generated terrain (continents/coastlines). */
  seed: number;
}

const ASPECT = 0.5; // 2:1 equirectangular
const MAX_LABELS = 44;

/** Wrap a nation name to at most two balanced lines (like "Kingdom of / Tolosania") when it is long. */
function wrapLabel(name: string): string[] {
  const words = name.split(" ");
  if (words.length < 2 || name.length <= 11) return [name];
  // Find the split point that most evenly balances the two lines by character length.
  let best = 1;
  let bestDiff = Infinity;
  for (let i = 1; i < words.length; i++) {
    const a = words.slice(0, i).join(" ").length;
    const b = words.slice(i).join(" ").length;
    const diff = Math.abs(a - b);
    if (diff < bestDiff) {
      bestDiff = diff;
      best = i;
    }
  }
  return [words.slice(0, best).join(" "), words.slice(best).join(" ")];
}

export function WorldMap({ geometry, layer, map, terrain, hydrosphere, seed }: WorldMapProps) {
  const wrapRef = useRef<HTMLDivElement>(null);
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const [width, setWidth] = useState(760);

  useEffect(() => {
    const el = wrapRef.current;
    if (!el) return;
    const ro = new ResizeObserver((entries) => {
      const w = entries[0]?.contentRect.width;
      if (w) setWidth(Math.max(320, Math.floor(w)));
    });
    ro.observe(el);
    return () => ro.disconnect();
  }, []);

  const height = Math.round(width * ASPECT);
  const dpr = typeof window !== "undefined" ? window.devicePixelRatio || 1 : 1;

  // Rebuilt only when a keyframe (map), geometry, or the active layer changes.
  const result = useMemo(
    () => renderField(geometry, map, terrain, (i) => layer.colorAt(i), hydrosphere, seed),
    [geometry, map, layer, terrain, hydrosphere, seed],
  );

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const ctx = canvas.getContext("2d");
    if (!ctx) return;
    const W = Math.round(width * dpr);
    const H = Math.round(height * dpr);
    canvas.width = W;
    canvas.height = H;

    // Supersample the high-res field down to the display (crisp, anti-aliased).
    ctx.imageSmoothingEnabled = true;
    ctx.imageSmoothingQuality = "high";
    ctx.clearRect(0, 0, W, H);
    ctx.drawImage(result.canvas, 0, 0, W, H);

    // Nation labels (largest territories first): upright sepia serif with a soft CREAM halo (the
    // antique-plate label treatment), wrapped to two balanced lines for long multi-word names.
    const labels = [...result.labels].sort((a, b) => b.size - a.size).slice(0, MAX_LABELS);
    ctx.textAlign = "center";
    ctx.textBaseline = "middle";
    ctx.lineJoin = "round";
    const scale = W / FW;
    for (const l of labels) {
      const px = (l.x / FW) * W;
      const py = (l.y / FH) * H;
      const fs = Math.max(10 * dpr, Math.min(30 * dpr, (10 + Math.sqrt(l.size) * 2.2) * scale));
      ctx.font = `600 ${fs}px Georgia, "Iowan Old Style", "Times New Roman", serif`;
      ctx.lineWidth = Math.max(2.5, fs * 0.26);
      const lines = wrapLabel(l.name);
      const lh = fs * 1.02;
      const y0 = py - ((lines.length - 1) * lh) / 2;
      for (let i = 0; i < lines.length; i++) {
        const ly = y0 + i * lh;
        ctx.strokeStyle = "rgba(244,238,220,0.78)"; // cream halo for legibility over any fill
        ctx.strokeText(lines[i], px, ly);
        ctx.fillStyle = "rgba(59,47,42,0.94)"; // dark sepia-brown ink
        ctx.fillText(lines[i], px, ly);
      }
    }
  }, [result, width, height, dpr]);

  // Surface view: describe the legend from what was actually painted, not a fixed Ocean/Land/Ice template.
  const shownLayer =
    terrain
      ? { ...layer, legend: { kind: "swatches", items: surfaceLegend(result.facts, result.solvent) } as Legend }
      : layer;

  // The honest surface note: name the solvent when there's a hydrosphere, or flag undifferentiated crust.
  const surfaceNote = !terrain
    ? null
    : hydrosphere > 0
      ? result.solvent
        ? result.solvent.name
        : "No liquid solvent (frozen/boiled)"
      : !result.facts.differentiated
        ? "Undifferentiated crust — no basins carved"
        : null;

  return (
    <div className="map-wrap" ref={wrapRef}>
      <div className="map-frame">
        <canvas ref={canvasRef} style={{ width, height }} className="map-canvas" />
        {/* A soft cartographic vignette + inner bevel, painted over the canvas for framed depth. */}
        <div className="map-vignette" aria-hidden="true" />
        {surfaceNote && (
          <div className="solvent-tag" title="Surface state at this world's temperature and water budget">
            {surfaceNote}
          </div>
        )}
      </div>
      <MapLegend layer={shownLayer} />
    </div>
  );
}
