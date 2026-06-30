// Cartographic world renderer — a clean political-map look (crisp coastlines, flat nation colours
// with sharp borders, a coastal-shelf glow, a faint graticule, and nation labels). Every field pixel
// is assigned to its nearest cell by a multi-source breadth-first flood (an O(pixels) Voronoi), then
// coloured by ocean / unclaimed land / owning civilization, with coastline and national borders
// stroked by edge detection. Pure Canvas2D — no GPU.

import type { Geometry, PerCellMapRenderLine } from "../feed/types";
import type { RGB } from "./colormap";
import { extent } from "./format";

// Field resolution — rendered high, then downscaled to the display canvas (supersampled ⇒ crisp).
export const FW = 1280;
export const FH = 640; // 2:1 equirectangular

// ---- Palette ---------------------------------------------------------------------------------

const OCEAN_DEEP: RGB = [46, 78, 122];
const OCEAN_SHELF: RGB = [86, 130, 170];

// --- SOLVENTS: life (and seas) need a LIQUID solvent, but not necessarily WATER. Which solvent is
//     liquid depends on the world's temperature — warm worlds get water, very cold worlds (Titan-like)
//     get methane/ethane, in between ammonia. The seas are coloured + labelled by whichever solvent is
//     liquid at the world's mean temperature; below/above all bands there is no liquid solvent. Bands
//     are in the model's raw temperature units (temperate Earth-like ≈ 1.6); provisional, not calibrated.
export interface Solvent {
  name: string;
  lo: number;
  hi: number;
  deep: RGB;
  shelf: RGB;
}
// Ordered cold → hot; bands MUST match the kernel's `SOLVENTS` table (the life-compatibility gate and
// the per-solvent vapour greenhouse). Eight solvents tiling 0.05 → 3.7 with no gaps.
const SOLVENTS: Solvent[] = [
  { name: "Nitrogen seas", lo: 0.05, hi: 0.18, deep: [120, 156, 178], shelf: [176, 200, 216] }, // pale icy cyan
  { name: "Methane seas", lo: 0.18, hi: 0.34, deep: [120, 78, 34], shelf: [176, 126, 58] }, // Titan-like, amber
  { name: "Ethane seas", lo: 0.34, hi: 0.5, deep: [108, 92, 56], shelf: [162, 142, 92] }, // dull khaki-amber
  { name: "Ammonia seas", lo: 0.5, hi: 0.78, deep: [78, 86, 120], shelf: [128, 134, 170] }, // muted violet-blue
  { name: "Hydrogen-sulfide seas", lo: 0.78, hi: 0.95, deep: [96, 110, 86], shelf: [148, 162, 130] }, // sallow green
  { name: "Water oceans", lo: 0.95, hi: 2.6, deep: OCEAN_DEEP, shelf: OCEAN_SHELF }, // Earth-like, blue
  { name: "Formamide seas", lo: 2.6, hi: 2.9, deep: [128, 96, 116], shelf: [180, 146, 166] }, // hot mauve
  { name: "Sulfuric-acid seas", lo: 2.9, hi: 3.7, deep: [120, 116, 40], shelf: [176, 170, 74] }, // Venus-hot, sickly yellow-green
];
/** The liquid solvent for a world at `meanTemp` (raw units), or null if frozen-solid / boiled-dry. */
export function classifySolvent(meanTemp: number): Solvent | null {
  for (const s of SOLVENTS) if (meanTemp >= s.lo && meanTemp < s.hi) return s;
  return null;
}
const COAST_LINE: RGB = [38, 52, 64];
const LAND_TAN: RGB = [206, 196, 168];
const LAND_ICE: RGB = [220, 222, 216];
const LAND_ARID: RGB = [210, 198, 156];
const GRATICULE: RGB = [70, 104, 150];

/** Distinct, lightly-pastel nation colour (golden-angle hue rotation for separation). */
export function civColor(i: number): RGB {
  const h = (i * 137.508 + 20) % 360;
  return hslToRgb(h, 0.5, 0.62);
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

function clamp01(v: number): number {
  return v < 0 ? 0 : v > 1 ? 1 : v;
}

// --- Client terrain generation (continents/coastlines) — coherent fractal value-noise over the
//     sphere's (lat, lon), seeded by the world seed. This is DISPLAY ONLY (the kernel owns the water
//     BUDGET via `hydrosphere`; the bathymetry shape is visualization), so transcendentals are fine.
function hash2(ix: number, iy: number, seed: number): number {
  let h = (Math.imul(ix, 374761393) ^ Math.imul(iy, 668265263) ^ Math.imul(seed | 0, 362437)) >>> 0;
  h = Math.imul(h ^ (h >>> 13), 1274126177) >>> 0;
  return (h & 65535) / 65535;
}
function smooth(t: number): number {
  return t * t * (3 - 2 * t);
}
function vnoise(x: number, y: number, seed: number): number {
  const ix = Math.floor(x);
  const iy = Math.floor(y);
  const fx = smooth(x - ix);
  const fy = smooth(y - iy);
  const a = hash2(ix, iy, seed);
  const b = hash2(ix + 1, iy, seed);
  const c = hash2(ix, iy + 1, seed);
  const d = hash2(ix + 1, iy + 1, seed);
  return a + (b - a) * fx + (c - a) * fy + (a - b - c + d) * fx * fy;
}
/** Coherent terrain elevation in [0,1] at a (lat, lon), as fractal Brownian noise seeded by the world. */
function terrainElevation(lat: number, lon: number, seed: number): number {
  // Map to a noise domain; a few octaves give continent-scale landmasses with finer coastline detail.
  const x = (lon + 180) / 36; // ~10 lattice cells around the equator
  const y = (90 - lat) / 36;
  let e = 0;
  let amp = 0.5;
  let freq = 1;
  for (let o = 0; o < 4; o++) {
    e += amp * vnoise(x * freq, y * freq, seed + o * 1013);
    amp *= 0.5;
    freq *= 2.1;
  }
  return clamp01(e);
}

function noise(x: number, y: number, s: number): number {
  let h = (Math.imul(x + 1, 374761393) + Math.imul(y + 1, 668265263) + Math.imul(s + 1, 362437)) | 0;
  h = (h ^ (h >>> 13)) >>> 0;
  return (h & 1023) / 1023;
}

// ---- Public result -------------------------------------------------------------------------

export interface WorldLabel {
  x: number; // field coords (0..FW)
  y: number; // field coords (0..FH)
  name: string;
  size: number; // relative font weight by territory extent
}
export interface RenderResult {
  canvas: HTMLCanvasElement;
  labels: WorldLabel[];
  /** The world's liquid solvent (water/ammonia/methane), or null if it has no liquid / no hydrosphere. */
  solvent: Solvent | null;
}

// ---- The renderer ----------------------------------------------------------------------------

export function renderField(
  geometry: Geometry,
  map: PerCellMapRenderLine,
  terrain: boolean,
  colorAt?: (i: number) => RGB,
  hydrosphere = 0,
  seed = 0,
): RenderResult {
  const n = geometry.n_cells;
  // Which solvent is LIQUID on this world depends on its mean temperature (water / ammonia / methane).
  let meanTemp = 0;
  for (let i = 0; i < n; i++) meanTemp += map.surface_temp[i];
  meanTemp = n > 0 ? meanTemp / n : 0;
  const solvent = terrain && hydrosphere > 0 ? classifySolvent(meanTemp) : null;
  const oceanDeep = solvent ? solvent.deep : OCEAN_DEEP;
  const oceanShelf = solvent ? solvent.shelf : OCEAN_SHELF;
  // The world's seas stand at this elevation when it carries a hydrosphere AND a liquid solvent. A cell
  // whose generated terrain is below the waterline floods (sea); above stands as land. A world with no
  // liquid solvent (frozen-solid or boiled-dry) has no seas.
  const waterline = solvent ? clamp01(0.18 + hydrosphere / (hydrosphere + 7)) : -1;
  const N = FW * FH;
  const cellOf = new Int32Array(N).fill(-1);

  // Seeds: scatter each cell to its pixel.
  const queue = new Int32Array(N);
  let qt = 0;
  for (let i = 0; i < n; i++) {
    const x = clampi(Math.floor(((geometry.lon[i] + 180) / 360) * FW), 0, FW - 1);
    const y = clampi(Math.floor(((90 - geometry.lat[i]) / 180) * FH), 0, FH - 1);
    const idx = y * FW + x;
    if (cellOf[idx] < 0) {
      cellOf[idx] = i;
      queue[qt++] = idx;
    }
  }
  // Multi-source BFS flood (Manhattan Voronoi) — longitude wraps, latitude clamps.
  for (let qh = 0; qh < qt; qh++) {
    const idx = queue[qh];
    const c = cellOf[idx];
    const x = idx % FW;
    const y = (idx / FW) | 0;
    const nb4 = [
      y * FW + (x + 1 === FW ? 0 : x + 1),
      y * FW + (x === 0 ? FW - 1 : x - 1),
      y > 0 ? idx - FW : -1,
      y < FH - 1 ? idx + FW : -1,
    ];
    for (let k = 0; k < 4; k++) {
      const nidx = nb4[k];
      if (nidx >= 0 && cellOf[nidx] < 0) {
        cellOf[nidx] = c;
        queue[qt++] = nidx;
      }
    }
  }

  // Per-cell classification.
  const [tLo, tHi] = extent(map.surface_temp);
  const [gLo, gHi] = extent(map.gpp);
  const tSpan = tHi - tLo || 1;
  const gSpan = gHi - gLo || 1;
  const isOcean = new Uint8Array(n);
  const owner = new Int32Array(n);
  const landR = new Uint8Array(n);
  const landG = new Uint8Array(n);
  const landB = new Uint8Array(n);
  for (let i = 0; i < n; i++) {
    // Ocean = the world has a hydrosphere AND this cell's terrain sits below the waterline. The terrain
    // is generated on the client from the world seed (coherent fractal continents); the WATER BUDGET
    // that sets the waterline is the kernel's `hydrosphere` quantity. A civ-held cell never reads as
    // open ocean (its people are on land).
    const elev = terrain && waterline >= 0 ? terrainElevation(geometry.lat[i], geometry.lon[i], seed) : 1;
    owner[i] = map.influence_owner ? map.influence_owner[i] : -1;
    isOcean[i] = elev < waterline && owner[i] < 0 ? 1 : 0;
    let col: RGB;
    if (!terrain && colorAt) col = colorAt(i);
    else if (owner[i] >= 0) col = civColor(owner[i]);
    else {
      const t = (map.surface_temp[i] - tLo) / tSpan;
      const g = (map.gpp[i] - gLo) / gSpan;
      // Snow caps on cold HIGH ground; arid/temperate land otherwise.
      col = t < 0.14 && elev > waterline + 0.25 ? LAND_ICE : g < 0.3 ? LAND_ARID : LAND_TAN;
    }
    landR[i] = clampi(col[0], 0, 255);
    landG[i] = clampi(col[1], 0, 255);
    landB[i] = clampi(col[2], 0, 255);
  }

  // Coastal-shelf distance (ocean pixels near land) — a second bounded BFS.
  const HALO = 14;
  const dist = new Int16Array(N).fill(HALO + 1);
  qt = 0;
  for (let idx = 0; idx < N; idx++) {
    if (terrain && isOcean[cellOf[idx]]) {
      const x = idx % FW;
      const y = (idx / FW) | 0;
      const r = y * FW + (x + 1 === FW ? 0 : x + 1);
      const l = y * FW + (x === 0 ? FW - 1 : x - 1);
      const u = y > 0 ? idx - FW : idx;
      const d = y < FH - 1 ? idx + FW : idx;
      if (!isOcean[cellOf[r]] || !isOcean[cellOf[l]] || !isOcean[cellOf[u]] || !isOcean[cellOf[d]]) {
        dist[idx] = 0;
        queue[qt++] = idx;
      }
    }
  }
  for (let qh = 0; qh < qt; qh++) {
    const idx = queue[qh];
    const dd = dist[idx];
    if (dd >= HALO) continue;
    const x = idx % FW;
    const y = (idx / FW) | 0;
    const nb = [
      y * FW + (x + 1 === FW ? 0 : x + 1),
      y * FW + (x === 0 ? FW - 1 : x - 1),
      y > 0 ? idx - FW : -1,
      y < FH - 1 ? idx + FW : -1,
    ];
    for (let k = 0; k < 4; k++) {
      const nidx = nb[k];
      if (nidx >= 0 && isOcean[cellOf[nidx]] && dist[nidx] > dd + 1) {
        dist[nidx] = dd + 1;
        queue[qt++] = nidx;
      }
    }
  }

  // Paint.
  const canvas = document.createElement("canvas");
  canvas.width = FW;
  canvas.height = FH;
  const ctx = canvas.getContext("2d")!;
  const img = ctx.createImageData(FW, FH);
  const buf = img.data;
  const GX = FW / 18;
  const GY = FH / 9;

  for (let y = 0; y < FH; y++) {
    for (let x = 0; x < FW; x++) {
      const idx = y * FW + x;
      const c = cellOf[idx];
      const oc = isOcean[c];
      let r: number, g: number, b: number;

      if (terrain && oc) {
        // Ocean: deep → shelf glow near coasts + subtle texture + faint graticule.
        const d = dist[idx];
        const shelf = d <= HALO ? 1 - d / (HALO + 1) : 0;
        const t = noise(x, y, 1) * 0.06 - 0.03;
        r = oceanDeep[0] + (oceanShelf[0] - oceanDeep[0]) * shelf;
        g = oceanDeep[1] + (oceanShelf[1] - oceanDeep[1]) * shelf;
        b = oceanDeep[2] + (oceanShelf[2] - oceanDeep[2]) * shelf;
        r += r * t;
        g += g * t;
        b += b * t;
        if (x % GX < 1 || y % GY < 1) {
          r = (r + GRATICULE[0]) / 2;
          g = (g + GRATICULE[1]) / 2;
          b = (b + GRATICULE[2]) / 2;
        }
      } else {
        // Land/data fill.
        r = landR[c];
        g = landG[c];
        b = landB[c];
        if (terrain) {
          const xr = x + 1 === FW ? 0 : x + 1;
          const cr = cellOf[y * FW + xr];
          const cd = y < FH - 1 ? cellOf[idx + FW] : c;
          const coast = isOcean[cr] || isOcean[cd];
          const natBorder =
            (!isOcean[cr] && owner[cr] !== owner[c]) || (!isOcean[cd] && owner[cd] !== owner[c]);
          if (coast) {
            r = COAST_LINE[0];
            g = COAST_LINE[1];
            b = COAST_LINE[2];
          } else if (natBorder) {
            r *= 0.62;
            g *= 0.62;
            b *= 0.62;
          } else {
            // gentle interior texture
            const t = noise(x, y, 2) * 0.05 - 0.025;
            r += r * t;
            g += g * t;
            b += b * t;
          }
        }
      }
      const o = idx * 4;
      buf[o] = r;
      buf[o + 1] = g;
      buf[o + 2] = b;
      buf[o + 3] = 255;
    }
  }
  ctx.putImageData(img, 0, 0);

  return { canvas, labels: terrain ? buildLabels(geometry, owner, isOcean) : [], solvent };
}

// ---- Nation labels ---------------------------------------------------------------------------

function buildLabels(geometry: Geometry, owner: Int32Array, isOcean: Uint8Array): WorldLabel[] {
  const n = geometry.n_cells;
  const acc = new Map<number, { sx: number; sy: number; cnt: number }>();
  for (let i = 0; i < n; i++) {
    const o = owner[i];
    if (o < 0 || isOcean[i]) continue;
    const x = ((geometry.lon[i] + 180) / 360) * FW;
    const y = ((90 - geometry.lat[i]) / 180) * FH;
    const a = acc.get(o) ?? { sx: 0, sy: 0, cnt: 0 };
    a.sx += x;
    a.sy += y;
    a.cnt += 1;
    acc.set(o, a);
  }
  const labels: WorldLabel[] = [];
  for (const [civ, a] of acc) {
    if (a.cnt < 2) continue; // skip tiny one-cell holdings
    labels.push({
      x: a.sx / a.cnt,
      y: a.sy / a.cnt,
      name: nationName(civ),
      size: a.cnt,
    });
  }
  return labels;
}

const NAME_A = [
  "Hess", "Tolos", "Lune", "Leon", "Ypres", "Hagen", "Dith", "Bathon", "Vorn", "Mor", "Kresh",
  "Astra", "Brad", "Sarn", "Tula", "Krash", "Madri", "Cael", "Drav", "Oren", "Pylos", "Zofia",
  "Lerth", "Croto", "Sten", "Norv", "Faver", "Izur", "Spila", "Bogor", "Talvan", "Setaj", "Komai",
  "Vilsk", "Monten", "Yawan", "Chiura", "Scata", "Itomer", "Resh", "Olyt", "Pyat", "Neva", "Dast",
];
const NAME_B = [
  "onia", "ania", "burg", "ia", "land", "mark", "stan", "esia", "ovia", "heim", "gard", "wick",
  "grad", "sk", "ton", "aria", "oste", "vik", "mere", "for",
];
const NAME_TYPE = ["Empire", "Republic", "Kingdom", "Tribal Alliance", "Federation", "Dominion", "Free State"];

/** A deterministic, map-flavoured display name for a civilization index (cosmetic label only). */
export function nationName(i: number): string {
  const base = NAME_A[(i * 7 + 3) % NAME_A.length] + NAME_B[(i * 5 + 1) % NAME_B.length];
  return i % 3 === 1 ? `${base} ${NAME_TYPE[(i * 3) % NAME_TYPE.length]}` : base;
}

function clampi(v: number, lo: number, hi: number): number {
  return v < lo ? lo : v > hi ? hi : v;
}

// Legend swatches for the Surface view.
export const SURFACE_LEGEND: Array<{ color: RGB; label: string }> = [
  { color: OCEAN_DEEP, label: "Ocean" },
  { color: LAND_TAN, label: "Land" },
  { color: LAND_ICE, label: "Ice" },
  { color: [210, 120, 210], label: "Nations" },
];
