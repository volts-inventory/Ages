// The world map: a smooth, soft top-down view of the planet. Per-cell fields are splatted into a
// low-res field canvas (see lib/worldpaint) and bilinearly upscaled here, with a soft top-light and
// vignette for depth. The Surface view feathers each civilization's territory on as a distinct
// coloured splotch; the analytical views colour the same field by their colormap. Pure Canvas2D.

import { useEffect, useMemo, useRef, useState } from "react";
import type { Geometry, PerCellMapRenderLine } from "../feed/types";
import type { MapLayer } from "../lib/mapLayer";
import { biomeColorFn, renderField } from "../lib/worldpaint";
import { MapLegend } from "./MapLegend";

export interface WorldMapProps {
  geometry: Geometry;
  layer: MapLayer;
  map: PerCellMapRenderLine;
  /** Surface view ⇒ biome colours + civilization territory splotches; otherwise the layer colormap. */
  terrain: boolean;
}

const ASPECT = 0.5; // 2:1 equirectangular

export function WorldMap({ geometry, layer, map, terrain }: WorldMapProps) {
  const wrapRef = useRef<HTMLDivElement>(null);
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const [width, setWidth] = useState(720);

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

  // The soft field is rebuilt only when a keyframe (map), geometry, or the active layer changes.
  const field = useMemo(
    () => renderField(geometry, map, terrain ? biomeColorFn(map) : (i) => layer.colorAt(i), terrain),
    [geometry, map, layer, terrain],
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

    // Smooth bilinear upscale of the low-res field.
    ctx.imageSmoothingEnabled = true;
    ctx.imageSmoothingQuality = "high";
    ctx.clearRect(0, 0, W, H);
    ctx.drawImage(field, 0, 0, W, H);

    // Soft top light for a little dimensionality.
    const light = ctx.createLinearGradient(0, 0, 0, H);
    light.addColorStop(0, "rgba(255,255,255,0.10)");
    light.addColorStop(0.4, "rgba(255,255,255,0.0)");
    light.addColorStop(1, "rgba(0,0,0,0.12)");
    ctx.fillStyle = light;
    ctx.fillRect(0, 0, W, H);

    // Vignette.
    const vig = ctx.createRadialGradient(
      W / 2,
      H / 2,
      Math.min(W, H) * 0.28,
      W / 2,
      H / 2,
      Math.max(W, H) * 0.62,
    );
    vig.addColorStop(0, "rgba(0,0,0,0)");
    vig.addColorStop(1, "rgba(2,5,12,0.45)");
    ctx.fillStyle = vig;
    ctx.fillRect(0, 0, W, H);
  }, [field, width, height, dpr]);

  return (
    <div className="map-wrap" ref={wrapRef}>
      <canvas ref={canvasRef} style={{ width, height }} className="map-canvas" />
      <MapLegend layer={layer} />
    </div>
  );
}
