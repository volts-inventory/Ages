// Rasterize per-cell data into an equirectangular canvas: each cell is drawn at its (lat, lon) with a
// size that grows toward the poles so the equal-area tessellation tiles seamlessly. Used both as the
// flat map and as the 3D globe's surface texture (an equirectangular image maps straight onto a UV
// sphere). An optional blur softens the cell edges into an organic planet surface.

import type { Geometry } from "../feed/types";
import { rgbCss, type RGB } from "./colormap";

export function rasterizeEquirect(
  geometry: Geometry,
  colorAt: (i: number) => RGB,
  width: number,
  height: number,
  opts?: { background?: string; blur?: number; jitter?: number },
): HTMLCanvasElement {
  const canvas = document.createElement("canvas");
  canvas.width = width;
  canvas.height = height;
  const ctx = canvas.getContext("2d");
  if (!ctx) return canvas;

  ctx.fillStyle = opts?.background ?? "#0a0d15";
  ctx.fillRect(0, 0, width, height);

  const n = geometry.n_cells;
  if (!n) return canvas;

  if (opts?.blur && opts.blur > 0) ctx.filter = `blur(${opts.blur}px)`;
  const jitter = opts?.jitter ?? 0;

  const base = (1.35 * width) / Math.sqrt(Math.max(1, 2 * n));
  for (let i = 0; i < n; i++) {
    const lon = geometry.lon[i];
    const lat = geometry.lat[i];
    const x = ((lon + 180) / 360) * width;
    const y = ((90 - lat) / 180) * height;
    const cos = Math.cos((lat * Math.PI) / 180);
    const s = Math.min(width / 6, base / Math.max(0.1, cos));
    const half = s / 2;
    const [r, g, b] = colorAt(i);
    if (jitter > 0) {
      // Deterministic per-cell brightness wobble → painted terrain texture instead of flat tiles.
      const h = (Math.imul(i + 1, 2654435761) >>> 0) & 255;
      const f = 1 + (h / 255 - 0.5) * jitter;
      ctx.fillStyle = `rgb(${clamp(r * f)},${clamp(g * f)},${clamp(b * f)})`;
    } else {
      ctx.fillStyle = rgbCss([r, g, b]);
    }
    ctx.fillRect(x - half, y - half, s + 0.9, s + 0.9);
  }
  ctx.filter = "none";
  return canvas;
}

function clamp(v: number): number {
  const x = Math.round(v);
  return x < 0 ? 0 : x > 255 ? 255 : x;
}
