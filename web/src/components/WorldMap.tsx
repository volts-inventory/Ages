// The world map, drawn SimCity (1989, MS-DOS) style: the planet is projected onto a square-tile
// grid and painted from a pixel-art atlas in a chunky EGA/VGA palette, nearest-neighbour upscaled so
// the pixels stay crisp and fat. The "Surface" view is the full terrain+city board (animated water,
// blinking city windows, growing settlements); the analytical layers (temperature, productivity, …)
// reuse the same tile grid but flood each tile with the layer's colormap, quantized into retro bands.
// Pure Canvas2D — no GPU/WebGL.

import { useEffect, useMemo, useRef } from "react";
import type { Geometry, PerCellMapRenderLine } from "../feed/types";
import type { MapLayer } from "../lib/mapLayer";
import { buildTileModel, getAtlas, NFRAMES, TILE } from "../lib/simcity";
import { MapLegend } from "./MapLegend";

export interface WorldMapProps {
  geometry: Geometry;
  layer: MapLayer;
  map: PerCellMapRenderLine;
  /** Surface view ⇒ paint terrain/city sprites; otherwise flood tiles with the layer colormap. */
  terrain: boolean;
}

export function WorldMap({ geometry, layer, map, terrain }: WorldMapProps) {
  const canvasRef = useRef<HTMLCanvasElement>(null);

  // The tile model is rebuilt only when a new keyframe (map) or the geometry arrives.
  const model = useMemo(() => buildTileModel(geometry, map), [geometry, map]);
  const atlas = useMemo(() => getAtlas(), []);

  // Precompute the per-tile colour for data layers (quantized into retro bands).
  const dataColors = useMemo(() => {
    if (terrain) return null;
    const out = new Array<string>(model.cell.length);
    for (let i = 0; i < model.cell.length; i++) {
      const ci = model.cell[i];
      const [r, g, b] = ci >= 0 ? layer.colorAt(ci) : [10, 12, 20];
      out[i] = `rgb(${band(r)},${band(g)},${band(b)})`;
    }
    return out;
  }, [terrain, model, layer]);

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const ctx = canvas.getContext("2d");
    if (!ctx) return;
    canvas.width = model.cols * TILE;
    canvas.height = model.rows * TILE;
    ctx.imageSmoothingEnabled = false;

    let raf = 0;
    let prevFrame = -1;
    const start = performance.now();

    const drawTerrain = (frame: number) => {
      const src = atlas.canvas;
      for (let ty = 0; ty < model.rows; ty++)
        for (let tx = 0; tx < model.cols; tx++) {
          const k = model.kind[ty * model.cols + tx];
          ctx.drawImage(src, k * TILE, frame * TILE, TILE, TILE, tx * TILE, ty * TILE, TILE, TILE);
        }
    };

    const drawData = () => {
      const colors = dataColors!;
      for (let ty = 0; ty < model.rows; ty++)
        for (let tx = 0; tx < model.cols; tx++) {
          ctx.fillStyle = colors[ty * model.cols + tx];
          ctx.fillRect(tx * TILE, ty * TILE, TILE, TILE);
        }
    };

    const loop = (now: number) => {
      const frame = Math.floor(((now - start) / 1000) * 3) % NFRAMES; // ~3 fps animation
      if (terrain) {
        if (frame !== prevFrame) {
          drawTerrain(frame);
          prevFrame = frame;
        }
      } else if (prevFrame < 0) {
        drawData();
        prevFrame = 0;
      }
      raf = requestAnimationFrame(loop);
    };
    raf = requestAnimationFrame(loop);
    return () => cancelAnimationFrame(raf);
  }, [model, atlas, terrain, dataColors]);

  return (
    <div className="map-wrap">
      <canvas ref={canvasRef} className="map-canvas" />
      <MapLegend layer={layer} />
    </div>
  );
}

// Quantize a channel into 8 retro bands (0..255) for the data-layer look.
function band(v: number): number {
  const q = Math.round(v / 36) * 36;
  return q < 0 ? 0 : q > 255 ? 255 : q;
}
