// The world map, drawn SimCity-style: the planet is classified onto a tile grid and painted per
// pixel into an ImageData buffer — terrain textures plus continuous gridded cities (zoned buildings,
// sidewalks, parks, twinkling windows) for the Surface view, or the layer colormap quantized into
// retro bands for the analytical views. Nearest-neighbour upscaled by CSS for crisp fat pixels.
// Pure Canvas2D — no GPU/WebGL.

import { useEffect, useMemo, useRef } from "react";
import type { Geometry, PerCellMapRenderLine } from "../feed/types";
import type { MapLayer } from "../lib/mapLayer";
import { buildTileModel, COLS, NFRAMES, paintWorld, ROWS, SRC_H, SRC_W } from "../lib/simcity";
import { MapLegend } from "./MapLegend";

export interface WorldMapProps {
  geometry: Geometry;
  layer: MapLayer;
  map: PerCellMapRenderLine;
  /** Surface view ⇒ paint terrain/city pixels; otherwise flood tiles with the layer colormap. */
  terrain: boolean;
}

export function WorldMap({ geometry, layer, map, terrain }: WorldMapProps) {
  const canvasRef = useRef<HTMLCanvasElement>(null);

  // Tile model is rebuilt only on a new keyframe (map) or geometry.
  const model = useMemo(() => buildTileModel(geometry, map), [geometry, map]);

  // Per-tile colours for data layers (quantized into retro bands).
  const dataRGB = useMemo(() => {
    if (terrain) return null;
    const out = new Uint8Array(COLS * ROWS * 3);
    for (let i = 0; i < COLS * ROWS; i++) {
      const ci = model.cell[i];
      const [r, g, b] = ci >= 0 ? layer.colorAt(ci) : [10, 12, 24];
      out[i * 3] = band(r);
      out[i * 3 + 1] = band(g);
      out[i * 3 + 2] = band(b);
    }
    return out;
  }, [terrain, model, layer]);

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const ctx = canvas.getContext("2d");
    if (!ctx) return;
    canvas.width = SRC_W;
    canvas.height = SRC_H;
    const img = ctx.createImageData(SRC_W, SRC_H);

    let raf = 0;
    let prevFrame = -1;
    const start = performance.now();

    const loop = (now: number) => {
      const frame = Math.floor(((now - start) / 1000) * 3) % NFRAMES; // ~3 fps animation
      // Data layers are static; terrain animates (water + city lights).
      if (frame !== prevFrame || prevFrame < 0) {
        if (terrain || prevFrame < 0) {
          paintWorld(img.data, model, frame, dataRGB);
          ctx.putImageData(img, 0, 0);
        }
        prevFrame = frame;
      }
      raf = requestAnimationFrame(loop);
    };
    raf = requestAnimationFrame(loop);
    return () => cancelAnimationFrame(raf);
  }, [model, terrain, dataRGB]);

  return (
    <div className="map-wrap">
      <canvas ref={canvasRef} className="map-canvas" />
      <MapLegend layer={layer} />
    </div>
  );
}

// Quantize a channel into retro bands (0..255) for the data-layer look.
function band(v: number): number {
  const q = Math.round(v / 36) * 36;
  return q < 0 ? 0 : q > 255 ? 255 : q;
}
