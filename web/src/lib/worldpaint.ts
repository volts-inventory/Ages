// Smooth world renderer. The planet's per-cell fields are painted as overlapping soft radial
// "splats" onto a low-resolution field canvas, then bilinearly upscaled — so the surface reads as a
// soft, painterly globe with no blocky tiles (sparse worlds simply get larger, softer blobs).
// Civilizations are drawn as distinct translucent colored splotches over the cells they hold
// (per-cell `influence_owner`), feathered into organic territory blobs. Pure Canvas2D — no GPU.

import type { Geometry, PerCellMapRenderLine } from "../feed/types";
import type { RGB } from "./colormap";
import { extent } from "./format";

// Field resolution (upscaled smoothly to the display canvas).
export const FW = 960;
export const FH = 480; // 2:1 equirectangular

// ---- Biome palette (soft, satellite-ish) -----------------------------------------------------

const ICE: RGB = [226, 235, 245];
const TUNDRA: RGB = [120, 134, 118];
const STEPPE: RGB = [150, 156, 104];
const FOREST: RGB = [58, 110, 60];
const JUNGLE: RGB = [32, 96, 50];
const DESERT: RGB = [205, 188, 132];
const OCEAN_DEEP: RGB = [12, 32, 78];
const OCEAN_SHALLOW: RGB = [36, 104, 152];
const SEA_ICE: RGB = [196, 216, 232];

function mix(a: RGB, b: RGB, t: number): RGB {
  const k = t < 0 ? 0 : t > 1 ? 1 : t;
  return [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k, a[2] + (b[2] - a[2]) * k];
}
function norm(v: number, lo: number, span: number): number {
  if (span <= 0) return 0.5;
  const t = (v - lo) / span;
  return t < 0 ? 0 : t > 1 ? 1 : t;
}

/** Distinct vivid colour per civilization (golden-angle hue rotation for maximum separation). */
export function civColor(i: number): RGB {
  const h = (i * 137.508) % 360;
  return hslToRgb(h, 0.72, 0.56);
}

function hslToRgb(h: number, s: number, l: number): RGB {
  const c = (1 - Math.abs(2 * l - 1)) * s;
  const x = c * (1 - Math.abs(((h / 60) % 2) - 1));
  const m = l - c / 2;
  let r = 0,
    g = 0,
    b = 0;
  if (h < 60) [r, g, b] = [c, x, 0];
  else if (h < 120) [r, g, b] = [x, c, 0];
  else if (h < 180) [r, g, b] = [0, c, x];
  else if (h < 240) [r, g, b] = [0, x, c];
  else if (h < 300) [r, g, b] = [x, 0, c];
  else [r, g, b] = [c, 0, x];
  return [(r + m) * 255, (g + m) * 255, (b + m) * 255];
}

// ---- Biome classification (no civ tint — territory is a separate layer) -----------------------

interface BiomeCtx {
  tLo: number;
  tSpan: number;
  gLo: number;
  gSpan: number;
  sLo: number;
  sSpan: number;
}

function biomeColor(map: PerCellMapRenderLine, i: number, c: BiomeCtx): RGB {
  const cont = map.continental_area[i];
  const sea = map.sea_level[i];
  const t = Math.pow(norm(map.surface_temp[i], c.tLo, c.tSpan), 0.6);
  const g = norm(map.gpp[i], c.gLo, c.gSpan);
  if (sea > cont) {
    if (t < 0.12) return SEA_ICE;
    return mix(OCEAN_SHALLOW, OCEAN_DEEP, norm(sea, c.sLo, c.sSpan));
  }
  if (t < 0.2) return ICE;
  if (t < 0.4) return mix(ICE, TUNDRA, (t - 0.2) / 0.2);
  if (t < 0.72) return mix(STEPPE, FOREST, g);
  return mix(DESERT, JUNGLE, g);
}

function rgba([r, g, b]: RGB, a: number): string {
  return `rgba(${r | 0},${g | 0},${b | 0},${a})`;
}

// ---- Splat helpers ---------------------------------------------------------------------------

// One soft, opaque-cored radial blob. `core` sets where the feather begins: a small core (≈0.25,
// for the base surface) gives heavy overlap and a seamless wash; a large core (≈0.66, for territory)
// keeps regions defined with just an anti-aliased rim.
function splat(
  ctx: CanvasRenderingContext2D,
  x: number,
  y: number,
  r: number,
  color: RGB,
  a: number,
  core = 0.66,
) {
  const grad = ctx.createRadialGradient(x, y, 0, x, y, r);
  grad.addColorStop(0, rgba(color, a));
  grad.addColorStop(core, rgba(color, a));
  grad.addColorStop(1, rgba(color, 0));
  ctx.fillStyle = grad;
  ctx.fillRect(x - r, y - r, r * 2, r * 2);
}

/**
 * Render the world into a fresh field canvas (FW×FH). `colorFn` supplies each cell's base colour
 * (biome for the Surface view, the layer colormap for analytical views). When `withTerritory` is set,
 * civilization splotches are feathered on top from `influence_owner`.
 */
export function renderField(
  geometry: Geometry,
  map: PerCellMapRenderLine,
  colorFn: (i: number) => RGB,
  withTerritory: boolean,
): HTMLCanvasElement {
  const canvas = document.createElement("canvas");
  canvas.width = FW;
  canvas.height = FH;
  const ctx = canvas.getContext("2d")!;
  const n = geometry.n_cells;

  // Base wash so any thin gaps read as deep ocean / void rather than white.
  ctx.fillStyle = rgba(OCEAN_DEEP, 1);
  ctx.fillRect(0, 0, FW, FH);

  // Splat radius scales with each cell's share of the map area — just enough overlap to read as a
  // continuous surface. Sparse worlds get larger blobs (smooth, never blocky); dense worlds get fine
  // detail.
  const r = Math.max(4, 0.82 * Math.sqrt((FW * FH) / Math.max(1, n)));

  const px = (lon: number) => ((lon + 180) / 360) * FW;
  const py = (lat: number) => ((90 - lat) / 180) * FH;

  // Base surface — big overlap + a long feather so the surface reads as one seamless wash.
  const rb = r * 1.5;
  for (let i = 0; i < n; i++) {
    const x = px(geometry.lon[i]);
    const y = py(geometry.lat[i]);
    const col = colorFn(i);
    splat(ctx, x, y, rb, col, 1, 0.25);
    if (x < rb) splat(ctx, x + FW, y, rb, col, 1, 0.25); // longitude wrap
    else if (x > FW - rb) splat(ctx, x - FW, y, rb, col, 1, 0.25);
  }

  // Territory splotches.
  if (withTerritory) {
    const owner = map.influence_owner;
    const inf = map.influence_peak;
    let infMax = 0;
    for (let i = 0; i < n; i++) if (inf[i] > infMax) infMax = inf[i];
    if (owner && infMax > 0) {
      const terr = document.createElement("canvas");
      terr.width = FW;
      terr.height = FH;
      const tctx = terr.getContext("2d")!;
      const tr = r * 1.2;

      // Pass 1: a darkened halo, slightly larger, so each nation's territory reads as an outlined
      // region rather than a smear (interiors get covered by pass 2; only the rim keeps the outline).
      for (let i = 0; i < n; i++) {
        const civ = owner[i];
        if (civ < 0) continue;
        const [r0, g0, b0] = civColor(civ);
        const dark: RGB = [r0 * 0.35, g0 * 0.35, b0 * 0.35];
        const x = px(geometry.lon[i]);
        const y = py(geometry.lat[i]);
        splat(tctx, x, y, tr * 1.18, dark, 0.9);
        if (x < tr * 1.18) splat(tctx, x + FW, y, tr * 1.18, dark, 0.9);
        else if (x > FW - tr * 1.18) splat(tctx, x - FW, y, tr * 1.18, dark, 0.9);
      }
      // Pass 2: the vivid territory fill.
      for (let i = 0; i < n; i++) {
        const civ = owner[i];
        if (civ < 0) continue;
        const a = 0.55 + 0.4 * (inf[i] / infMax);
        const col = civColor(civ);
        const x = px(geometry.lon[i]);
        const y = py(geometry.lat[i]);
        splat(tctx, x, y, tr, col, a);
        if (x < tr) splat(tctx, x + FW, y, tr, col, a);
        else if (x > FW - tr) splat(tctx, x - FW, y, tr, col, a);
      }
      ctx.drawImage(terr, 0, 0);
    }
  }

  return canvas;
}

/** Build the per-cell biome colour function for the Surface view. */
export function biomeColorFn(map: PerCellMapRenderLine): (i: number) => RGB {
  const [tLo, tHi] = extent(map.surface_temp);
  const [gLo, gHi] = extent(map.gpp);
  const [sLo, sHi] = extent(map.sea_level);
  const c: BiomeCtx = { tLo, tSpan: tHi - tLo, gLo, gSpan: gHi - gLo, sLo, sSpan: sHi - sLo };
  return (i) => biomeColor(map, i, c);
}

// Legend swatches for the Surface view.
export const SURFACE_LEGEND: Array<{ color: RGB; label: string }> = [
  { color: OCEAN_DEEP, label: "Ocean" },
  { color: FOREST, label: "Land" },
  { color: DESERT, label: "Arid" },
  { color: ICE, label: "Ice" },
  { color: [210, 120, 210], label: "Civilizations" },
];
