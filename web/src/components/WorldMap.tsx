// The world map: a top-down, Age-of-Empires-style 2D view of the whole surface. The active layer is
// rasterized into a textured terrain image (per-cell painted variation), then civilization
// settlements are drawn as glowing, gently pulsing markers, with a vignette for depth. Pure Canvas2D
// — no GPU/WebGL needed — and animated via requestAnimationFrame.

import { useEffect, useMemo, useRef, useState } from "react";
import type { Geometry, PerCellMapRenderLine } from "../feed/types";
import type { MapLayer } from "../lib/mapLayer";
import { rasterizeEquirect } from "../lib/raster";
import { MapLegend } from "./MapLegend";

export interface WorldMapProps {
  geometry: Geometry;
  layer: MapLayer;
  /** The raw per-cell fields, for civilization-settlement markers. */
  map: PerCellMapRenderLine;
}

const ASPECT = 0.5; // 2:1 equirectangular
const MAX_MARKERS = 240;

interface Marker {
  x: number; // 0..1 of width
  y: number; // 0..1 of height
  strength: number; // 0..1
  phase: number;
}

export function WorldMap({ geometry, layer, map }: WorldMapProps) {
  const wrapRef = useRef<HTMLDivElement>(null);
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const [width, setWidth] = useState(640);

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
  const dpr = typeof window !== "undefined" ? window.devicePixelRatio || 1 : 1;

  // Textured terrain image, rebuilt only when geometry/layer/size changes.
  const surface = useMemo(
    () =>
      rasterizeEquirect(geometry, layer.colorAt, Math.round(width * dpr), Math.round(height * dpr), {
        blur: Math.max(0.5, (width * dpr) / 1100),
        jitter: 0.16,
      }),
    [geometry, layer, width, height, dpr],
  );

  // Settlement markers: the strongest civ-influence cells (capped so dense empires stay legible).
  const markers = useMemo<Marker[]>(() => {
    const inf = map.influence_peak;
    const n = geometry.n_cells;
    let maxInf = 0;
    for (let i = 0; i < n; i++) if (inf[i] > maxInf) maxInf = inf[i];
    if (maxInf <= 0) return [];
    const out: Marker[] = [];
    for (let i = 0; i < n; i++) {
      if (inf[i] <= 0) continue;
      out.push({
        x: (geometry.lon[i] + 180) / 360,
        y: (90 - geometry.lat[i]) / 180,
        strength: inf[i] / maxInf,
        phase: (i % 17) / 17,
      });
    }
    out.sort((a, b) => b.strength - a.strength);
    return out.slice(0, MAX_MARKERS);
  }, [geometry, map]);

  // Animated draw loop: terrain → settlements (pulsing) → vignette.
  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const ctx = canvas.getContext("2d");
    if (!ctx) return;
    const W = width;
    const H = height;
    canvas.width = Math.round(W * dpr);
    canvas.height = Math.round(H * dpr);

    let raf = 0;
    const start = performance.now();

    const vignette = ctx.createRadialGradient(
      (W / 2) * dpr,
      (H / 2) * dpr,
      Math.min(W, H) * 0.25 * dpr,
      (W / 2) * dpr,
      (H / 2) * dpr,
      Math.max(W, H) * 0.62 * dpr,
    );
    vignette.addColorStop(0, "rgba(0,0,0,0)");
    vignette.addColorStop(1, "rgba(2,4,9,0.55)");

    const draw = (now: number) => {
      const t = (now - start) / 1000;
      ctx.setTransform(1, 0, 0, 1, 0, 0);
      ctx.clearRect(0, 0, canvas.width, canvas.height);
      ctx.drawImage(surface, 0, 0, canvas.width, canvas.height);

      // Settlements.
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      for (const m of markers) {
        const px = m.x * W;
        const py = m.y * H;
        const pulse = 1 + 0.18 * Math.sin(t * 2.2 + m.phase * Math.PI * 2);
        const r = (2.4 + 3.6 * m.strength) * pulse;
        // Soft glow.
        const glow = ctx.createRadialGradient(px, py, 0, px, py, r * 3);
        glow.addColorStop(0, "rgba(255,214,120,0.55)");
        glow.addColorStop(1, "rgba(255,214,120,0)");
        ctx.fillStyle = glow;
        ctx.beginPath();
        ctx.arc(px, py, r * 3, 0, Math.PI * 2);
        ctx.fill();
        // Core dot with a dark ring.
        ctx.beginPath();
        ctx.arc(px, py, r, 0, Math.PI * 2);
        ctx.fillStyle = "#ffd86a";
        ctx.fill();
        ctx.lineWidth = 0.8;
        ctx.strokeStyle = "rgba(60,40,10,0.8)";
        ctx.stroke();
      }

      // Vignette.
      ctx.setTransform(1, 0, 0, 1, 0, 0);
      ctx.fillStyle = vignette;
      ctx.fillRect(0, 0, canvas.width, canvas.height);

      raf = requestAnimationFrame(draw);
    };
    raf = requestAnimationFrame(draw);
    return () => cancelAnimationFrame(raf);
  }, [surface, markers, width, height, dpr]);

  return (
    <div className="map-wrap" ref={wrapRef}>
      <canvas ref={canvasRef} style={{ width, height }} className="map-canvas" />
      <MapLegend layer={layer} />
    </div>
  );
}
