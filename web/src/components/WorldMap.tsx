// The world map: a clean political/cartographic view. Per-cell fields are rendered into a high-res
// field (crisp Voronoi fill with stroked coastlines + national borders + a coastal-shelf glow — see
// lib/worldpaint) and supersampled down to the display canvas, then nation labels are drawn over the
// top in a serif face. The analytical layers reuse the same crisp fill coloured by their colormap.
// Pure Canvas2D — no GPU.

import { useEffect, useMemo, useRef, useState } from "react";
import type { Geometry, PerCellMapRenderLine } from "../feed/types";
import type { MapLayer } from "../lib/mapLayer";
import { FH, FW, renderField } from "../lib/worldpaint";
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

    // Nation labels (largest territories first), serif with a soft outline.
    const labels = [...result.labels].sort((a, b) => b.size - a.size).slice(0, MAX_LABELS);
    ctx.textAlign = "center";
    ctx.textBaseline = "middle";
    ctx.lineJoin = "round";
    const scale = W / FW;
    for (const l of labels) {
      const px = (l.x / FW) * W;
      const py = (l.y / FH) * H;
      const fs = Math.max(11 * dpr, Math.min(34 * dpr, (11 + Math.sqrt(l.size) * 2.4) * scale));
      ctx.font = `italic 600 ${fs}px Georgia, "Times New Roman", serif`;
      ctx.lineWidth = Math.max(2, fs * 0.16);
      ctx.strokeStyle = "rgba(20,28,38,0.55)";
      ctx.strokeText(l.name, px, py);
      ctx.fillStyle = "rgba(28,34,40,0.92)";
      ctx.fillText(l.name, px, py);
    }
  }, [result, width, height, dpr]);

  return (
    <div className="map-wrap" ref={wrapRef}>
      <canvas ref={canvasRef} style={{ width, height }} className="map-canvas" />
      {terrain && hydrosphere > 0 && (
        <div className="solvent-tag" title="The liquid solvent at this world's temperature">
          {result.solvent ? result.solvent.name : "No liquid solvent (frozen/boiled)"}
        </div>
      )}
      <MapLegend layer={layer} />
    </div>
  );
}
