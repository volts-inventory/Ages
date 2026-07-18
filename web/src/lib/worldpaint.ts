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

// Antique-atlas ocean: a desaturated teal that lightens to a shelf tone near the coast.
const OCEAN_DEEP: RGB = [42, 92, 108];
const OCEAN_SHELF: RGB = [104, 152, 162];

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
const COAST_LINE: RGB = [60, 56, 50]; // a soft sepia coastline, not harsh black
const LAND_TAN: RGB = [212, 202, 172];
const LAND_ICE: RGB = [227, 229, 224];
const LAND_HALO: RGB = [238, 232, 210]; // cream inner-coast glow on land (antique land halo)
const LAND_GREEN: RGB = [150, 168, 110]; // vegetated lowland (high productivity)

// --- BIOMES: a Whittaker-style climate palette (temperature × moisture) so land reads as distinct
//     ecological regions — tundra, taiga, temperate forest, grassland, savanna, desert, tropical
//     forest, wetland — the varied patchwork of a fantasy-cartographer's world plate, rather than a
//     single arid→green ramp. Each cell (one temp, one moisture) resolves to ONE biome, so the coarse
//     Voronoi mesh reads as coloured regions. Desaturated to sit alongside the antique nation overlay.
const BIOME_POLAR_DESERT: RGB = [214, 214, 206]; // cold + dry: bare frost-scoured ground
const BIOME_TUNDRA: RGB = [180, 190, 168]; // cold + moist: pale sage moss
const BIOME_COLD_STEPPE: RGB = [190, 188, 142]; // cool + dry: dry grassland
const BIOME_TAIGA: RGB = [104, 134, 104]; // cool + moist: boreal conifer
const BIOME_COLD_DESERT: RGB = [212, 200, 156]; // temperate + arid
const BIOME_GRASSLAND: RGB = [188, 194, 122]; // temperate + mid: prairie yellow-green
const BIOME_TEMP_FOREST: RGB = [126, 160, 98]; // temperate + moist: broadleaf green
const BIOME_HOT_DESERT: RGB = [224, 202, 150]; // warm + arid: sand
const BIOME_SAVANNA: RGB = [206, 184, 108]; // warm + mid: golden savanna
const BIOME_WARM_FOREST: RGB = [116, 158, 92]; // warm + moist: subtropical woodland
const BIOME_TROP_DESERT: RGB = [226, 200, 156]; // hot + arid
const BIOME_TROP_SEASONAL: RGB = [160, 172, 96]; // hot + mid: monsoon woodland
const BIOME_TROP_FOREST: RGB = [92, 146, 84]; // hot + moist: rainforest
const BIOME_WETLAND: RGB = [132, 160, 112]; // very wet lowland: marsh/mangrove

/** Biome colour from normalized temperature `t` and moisture `m` (both in [0,1]) — a Whittaker grid. */
function biomeColor(t: number, m: number): RGB {
  if (t < 0.16) return m < 0.34 ? BIOME_POLAR_DESERT : BIOME_TUNDRA;
  if (t < 0.34) return m < 0.3 ? BIOME_COLD_STEPPE : BIOME_TAIGA;
  if (m > 0.9) return BIOME_WETLAND; // saturated lowlands read as marsh at any warm temperature
  if (t < 0.62) {
    if (m < 0.24) return BIOME_COLD_DESERT;
    if (m < 0.52) return BIOME_GRASSLAND;
    return BIOME_TEMP_FOREST;
  }
  if (t < 0.82) {
    if (m < 0.22) return BIOME_HOT_DESERT;
    if (m < 0.5) return BIOME_SAVANNA;
    return BIOME_WARM_FOREST;
  }
  if (m < 0.22) return BIOME_TROP_DESERT;
  if (m < 0.5) return BIOME_TROP_SEASONAL;
  return BIOME_TROP_FOREST;
}
const FOREST_DOT: RGB = [86, 112, 66]; // antique forest stipple (over any base)
const MOUNT_ROCK: RGB = [156, 138, 116]; // mountain rock-brown (shaded-relief tint)
const MOUNT_SNOW: RGB = [236, 236, 230]; // high-peak snow
const GRATICULE: RGB = [150, 196, 204]; // soft cyan lat/long lines, blended at low opacity
const PROVINCE_LINE: RGB = [78, 70, 58]; // thin sepia administrative subdivisions inside a nation
const MARITIME_LINE: RGB = [150, 196, 204]; // dashed offshore territorial-water boundary
// Opacity of the translucent political (nation) overlay painted over the physical terrain — high enough
// to read territories clearly, low enough that mountains / forests / coastlines show through.
const POLITICAL_OVERLAY_ALPHA = 0.58;

// --- A curated, desaturated antique palette (salmon / orange / coral / sand / olive / lime / sage /
//     warm-grey / tan / lavender / dusty-blue / clay) — distinct neighbours at LOW saturation, the look
//     of a printed atlas plate rather than saturated game colours. Cycled by nation index with a small
//     per-index value jitter so repeats across the cycle still read apart.
const NATION_PALETTE: RGB[] = [
  [224, 160, 122], // salmon
  [230, 166, 92], // warm orange
  [214, 134, 116], // coral red
  [228, 208, 132], // sand yellow
  [188, 196, 118], // olive
  [206, 214, 132], // lime
  [168, 198, 138], // sage green
  [190, 186, 166], // warm grey
  [210, 184, 140], // tan
  [186, 174, 196], // dusty lavender
  [156, 182, 188], // dusty teal-grey
  [206, 156, 132], // clay
];

/** Distinct, desaturated antique nation colour, cycled from the curated palette with a value jitter. */
export function civColor(i: number): RGB {
  const base = NATION_PALETTE[((i % NATION_PALETTE.length) + NATION_PALETTE.length) % NATION_PALETTE.length];
  // Lighten/darken slightly per cycle so the 13th+ nation does not exactly repeat the 1st.
  const cycle = Math.floor(i / NATION_PALETTE.length);
  const k = 1 + (((cycle * 37) % 7) - 3) * 0.035; // ±~10% value
  return [clampi(base[0] * k, 60, 245), clampi(base[1] * k, 60, 245), clampi(base[2] * k, 60, 245)];
}

function clamp01(v: number): number {
  return v < 0 ? 0 : v > 1 ? 1 : v;
}

/** Smooth 0→1 ramp between two edges (Hermite), clamped outside. */
function smoothstep(e0: number, e1: number, x: number): number {
  const t = clamp01((x - e0) / (e1 - e0 || 1));
  return t * t * (3 - 2 * t);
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

/** A small deterministic RNG (mulberry32) seeded by the world — drives the synthetic province seeds. */
function mulberry32(seed: number): () => number {
  let a = seed >>> 0;
  return () => {
    a |= 0;
    a = (a + 0x6d2b79f5) | 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

// Synthetic administrative-PROVINCE subdivision density (display only — the dense small-region texture
// of an antique political plate). The kernel's per-cell grid is far coarser than the hundreds of
// provinces a printed atlas shows, so the subdivisions are generated here as a finer seeded Voronoi.
const PROVINCE_SEEDS = 900;
/** Stable per-province value jitter in [-1,1] (so neighbouring provinces of one nation read slightly apart). */
function provinceJitter(p: number): number {
  return (noise(p & 1023, (p >>> 10) & 1023, 7) - 0.5) * 2;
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
  /** What the Surface view ACTUALLY painted — so the legend describes reality, not a fixed template. */
  facts: SurfaceFacts;
  /** Owner hit-testing for the Surface view (null for analytical layers) — see [`HitField`]. */
  hit: HitField | null;
}

/** Per-field-pixel owner lookup, so the UI can identify the empire (and its territory) under the cursor.
 *  All three arrays are the renderer's live buffers (no copy): `owner` is per CELL, indexed through the
 *  domain-warped `cellW`; `oceanPx` masks the sea. `owner[cellW[idx]]` is the civ at field pixel `idx`. */
export interface HitField {
  cellW: Int32Array; // warped cell index per field pixel
  owner: Int32Array; // dominant civ index per cell, -1 if unclaimed
  oceanPx: Uint8Array; // 1 where the field pixel is open sea
}

/** Ground-truth of the rendered Surface frame: only report legend swatches for features that appear. */
export interface SurfaceFacts {
  hasOcean: boolean; // any cell flooded below the solvent waterline
  hasIce: boolean; // any snow/ice land cell
  hasNations: boolean; // any civ-claimed cell
  /** The kernel carved real relief (orography present) ⇒ coastlines/mountains are meaningful. When
   *  false the crust is undifferentiated (stagnant tectonics never cut basins) — an honest young-world. */
  differentiated: boolean;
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

  // Synthetic PROVINCE subdivision — a finer seeded Voronoi (display only) giving the dense small-region
  // texture of an antique plate. Only drawn in the political/terrain view. Seeds are scattered
  // deterministically from the world seed; each field pixel takes its nearest province by the same flood.
  const provOf = new Int32Array(N).fill(-1);
  if (terrain) {
    const rng = mulberry32((seed ^ 0x9e3779b9) >>> 0);
    let pt = 0;
    for (let p = 0; p < PROVINCE_SEEDS; p++) {
      const x = clampi(Math.floor(rng() * FW), 0, FW - 1);
      const y = clampi(Math.floor(rng() * FH), 0, FH - 1);
      const idx = y * FW + x;
      if (provOf[idx] < 0) {
        provOf[idx] = p;
        queue[pt++] = idx;
      }
    }
    for (let qh = 0; qh < pt; qh++) {
      const idx = queue[qh];
      const pr = provOf[idx];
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
        if (nidx >= 0 && provOf[nidx] < 0) {
          provOf[nidx] = pr;
          queue[pt++] = nidx;
        }
      }
    }
  }

  // DOMAIN WARP — the key to an organic, hand-drawn look. The BFS flood above is a MANHATTAN Voronoi,
  // so raw cell/province boundaries are diamond-shaped. Here every pixel's cell + province LOOKUP is
  // displaced by a smooth two-octave noise field, so those straight diagonal edges dissolve into
  // wandering, natural region shapes. Coasts, biomes, provinces and nation borders are all read through
  // the SAME warp, so they stay mutually consistent — a coastline still separates a nation from the sea,
  // it just no longer looks like a grid. `cellW`/`provW` replace `cellOf`/`provOf` for all painting.
  const cellW = terrain ? new Int32Array(N) : cellOf;
  const provW = terrain ? new Int32Array(N) : provOf;
  if (terrain) {
    const AMP = 12; // warp reach in pixels (≈ a cell radius at typical grids)
    for (let y = 0; y < FH; y++) {
      for (let x = 0; x < FW; x++) {
        const idx = y * FW + x;
        let dx =
          ((vnoise(x / 38, y / 38, seed ^ 0x2ab1) - 0.5) +
            (vnoise(x / 15, y / 15, seed ^ 0x5c3d) - 0.5) * 0.5) *
          AMP *
          1.5;
        let dy =
          ((vnoise((x + 130) / 38, (y + 70) / 38, seed ^ 0x71fe) - 0.5) +
            (vnoise((x + 40) / 15, (y + 90) / 15, seed ^ 0x1234) - 0.5) * 0.5) *
          AMP *
          1.5;
        const edge = Math.min(x, FW - 1 - x);
        if (edge < AMP) dx *= edge / AMP; // damp the warp at the wrapped longitude seam
        let sx = Math.round(x + dx) % FW;
        if (sx < 0) sx += FW;
        let sy = Math.round(y + dy);
        if (sy < 0) sy = 0;
        else if (sy >= FH) sy = FH - 1;
        const sidx = sy * FW + sx;
        cellW[idx] = cellOf[sidx];
        provW[idx] = provOf[sidx];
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
  const veg = new Float32Array(n); // normalized gpp per cell → forest-stipple density

  // ELEVATION SOURCE (truthful map): use the REAL kernel `orography` field (tectonic uplift − erosion,
  // present from genesis) normalized to the frame's highest peak. This single field drives BOTH the
  // coastline (sea below the hydrosphere waterline) AND the mountains (high elevation), so water and
  // relief are coherent and come from the simulation — not client noise. Falls back to the client
  // fractal only for an OLD feed that predates the field (so old records still render).
  const oroArr = map.orography ?? [];
  let oroMax = 0;
  for (let i = 0; i < n; i++) if (oroArr[i] > oroMax) oroMax = oroArr[i];
  const oroScale = oroMax > 1e-6 ? 1 / oroMax : 0;
  const elevOf = (i: number): number =>
    oroScale > 0 ? clamp01(oroArr[i] * oroScale) : terrainElevation(geometry.lat[i], geometry.lon[i], seed);

  // Ground-truth accumulators for the honest legend (see SurfaceFacts).
  let anyOcean = false;
  let anyIce = false;
  let anyNation = false;
  const cellElev = new Float32Array(n); // per-cell elevation (reused for the per-pixel coast + relief)
  for (let i = 0; i < n; i++) {
    // Ocean = the world has a hydrosphere AND this cell's REAL elevation (kernel orography) sits below
    // the waterline (set by the kernel's `hydrosphere` water budget). A civ-held cell never reads as
    // open ocean (its people are on land).
    const elev = terrain && waterline >= 0 ? elevOf(i) : 1;
    cellElev[i] = elev;
    owner[i] = map.influence_owner ? map.influence_owner[i] : -1;
    isOcean[i] = elev < waterline && owner[i] < 0 ? 1 : 0;
    if (isOcean[i]) anyOcean = true;
    if (owner[i] >= 0) anyNation = true;
    const t = (map.surface_temp[i] - tLo) / tSpan;
    const g = clamp01((map.gpp[i] - gLo) / gSpan);
    veg[i] = g;
    let col: RGB;
    // EVERY land cell (owned or not) gets a TERRAIN base — the nation colour is applied later as a
    // translucent political OVERLAY, so mountains / forests / coastlines stay visible under a territory.
    if (!terrain && colorAt) col = colorAt(i);
    else if ((t < 0.13 && elev > waterline + 0.15) || t < 0.05) {
      col = LAND_ICE; // permanent ice on the coldest / high cold ground
      anyIce = true;
    } else {
      // Climate biome from temperature × moisture (gpp proxy): distinct ecological regions, the varied
      // patchwork of a fantasy world plate rather than one arid→green gradient.
      col = biomeColor(t, g);
      if (t < 0.16) anyIce = true; // the coldest biomes count toward the ice/tundra legend swatch
    }
    landR[i] = clampi(col[0], 0, 255);
    landG[i] = clampi(col[1], 0, 255);
    landB[i] = clampi(col[2], 0, 255);
  }

  // ---- PER-PIXEL ELEVATION + COASTLINE ----------------------------------------------------------
  // The coarse cell mesh would give blocky diamond-shaped coasts (the Voronoi flood is Manhattan). To
  // read like a hand-drawn world map, land vs. sea is decided PER PIXEL from the cell's elevation plus a
  // low-frequency domain-warp: the warp pushes the waterline crossing back and forth at a sub-cell scale,
  // dissolving the straight diagonal cell edges into organic, wiggling coastlines, bays, and headlands.
  // The same warped field drives the mountain relief and rivers, so coasts and terrain stay coherent.
  const elevPx = terrain ? new Float32Array(N) : new Float32Array(0); // detailed field: coast + relief
  const elevFlow = terrain ? new Float32Array(N) : new Float32Array(0); // smooth field: river routing
  const oceanPx = terrain ? new Uint8Array(N) : new Uint8Array(0);
  if (terrain) {
    for (let idx = 0; idx < N; idx++) {
      const c = cellW[idx];
      const x = idx % FW;
      const y = (idx / FW) | 0;
      // Low-frequency coast warp (two octaves) faded to zero at the longitude seam so the wrapped map
      // edges show no hard discontinuity. This SMOOTH warp gives cross-cell gradients that rivers can
      // drain along; a finer grain is added only to the detailed field, so it doesn't pit the drainage.
      let warp =
        (vnoise(x / 22, y / 22, seed ^ 0x1b3c) - 0.5) * 0.13 +
        (vnoise(x / 9.5, y / 9.5, seed ^ 0x77a1) - 0.5) * 0.042;
      const edge = Math.min(x, FW - 1 - x);
      if (edge < 10) warp *= edge / 10;
      const smoothE = clamp01(cellElev[c] + warp);
      elevFlow[idx] = smoothE;
      const tex = (noise(x >> 1, y >> 1, 4) - 0.5) * 0.05; // fine ridge grain (cosmetic, detail only)
      const e = clamp01(smoothE + tex);
      elevPx[idx] = e;
      // A claimed cell is never open sea (its people are on land); unclaimed low ground floods.
      oceanPx[idx] = waterline >= 0 && e < waterline && owner[c] < 0 ? 1 : 0;
    }
    // Despeckle: flip any pixel that differs from ALL four of its neighbours, erasing single-pixel
    // islands and lakes so the warped coastline reads as clean shoreline rather than noise.
    const clean = oceanPx.slice();
    for (let y = 1; y < FH - 1; y++) {
      for (let x = 0; x < FW; x++) {
        const idx = y * FW + x;
        const s = oceanPx[idx];
        const rr = oceanPx[y * FW + (x + 1 === FW ? 0 : x + 1)];
        const ll = oceanPx[y * FW + (x === 0 ? FW - 1 : x - 1)];
        if (rr !== s && ll !== s && oceanPx[idx - FW] !== s && oceanPx[idx + FW] !== s) {
          clean[idx] = s ? 0 : 1;
        }
      }
    }
    oceanPx.set(clean);
  }

  // Unified DISTANCE-TO-COAST (both sides) — one bounded BFS seeded from every land/ocean transition,
  // flooding through ALL pixels. Drives three antique-map cues from one field: the ocean SHELF glow
  // (ocean, dist ≤ HALO), the cream LAND HALO just inside the coast (land, dist ≤ HALO_LAND), and the
  // dashed MARITIME boundary offshore (ocean, dist ≈ MARITIME_D).
  const HALO = 14; // ocean shelf reach
  const HALO_LAND = 9; // land inner-coast cream halo reach
  const MARITIME_D = 20; // offshore territorial-water boundary distance
  const MAXD = 24;
  const dist = new Int16Array(N).fill(MAXD + 1);
  qt = 0;
  if (terrain) {
    for (let idx = 0; idx < N; idx++) {
      const oc = oceanPx[idx];
      const x = idx % FW;
      const y = (idx / FW) | 0;
      const r = y * FW + (x + 1 === FW ? 0 : x + 1);
      const l = y * FW + (x === 0 ? FW - 1 : x - 1);
      const u = y > 0 ? idx - FW : idx;
      const d = y < FH - 1 ? idx + FW : idx;
      // A coast pixel touches the opposite side (land<->ocean) in its 4-neighbourhood.
      if (oc !== oceanPx[r] || oc !== oceanPx[l] || oc !== oceanPx[u] || oc !== oceanPx[d]) {
        dist[idx] = 0;
        queue[qt++] = idx;
      }
    }
    for (let qh = 0; qh < qt; qh++) {
      const idx = queue[qh];
      const dd = dist[idx];
      if (dd >= MAXD) continue;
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
        if (nidx >= 0 && dist[nidx] > dd + 1) {
          dist[nidx] = dd + 1;
          queue[qt++] = nidx;
        }
      }
    }
  }

  // ---- RIVERS: D8 flow accumulation over the per-pixel elevation field --------------------------
  // The signature feature of a fantasy world map. Every land pixel routes its rainfall (a base drip
  // plus a moisture bonus from its cell's vegetation) downhill to its lowest 8-neighbour; the ocean is
  // a bottomless sink, so flow drains to the coast. Processing pixels HIGH→LOW (an O(N) counting sort by
  // elevation) means every upstream pixel has already contributed before a pixel is routed, so one pass
  // accumulates whole drainage basins. Pixels whose accumulated flow crosses a threshold are stamped as
  // river, wider and bluer as more of the basin drains through them — tapering trunks fed by tributaries.
  const hasRivers = terrain && oroScale > 0;
  const riverStrength = new Float32Array(hasRivers ? N : 0);
  // Fresh-water channel colour: derived from the world's solvent (a touch brighter/bluer than its seas)
  // so methane or ammonia worlds get rivers in their own hue; water worlds get a clear river blue.
  const riverColor: RGB = solvent
    ? [
        clampi((solvent.deep[0] + solvent.shelf[0]) * 0.46, 0, 255),
        clampi((solvent.deep[1] + solvent.shelf[1]) * 0.5, 0, 255),
        clampi((solvent.deep[2] + solvent.shelf[2]) * 0.58, 0, 255),
      ]
    : [96, 140, 172];
  if (hasRivers) {
    const flow = new Float32Array(N);
    const LEVELS = 2048;
    const count = new Int32Array(LEVELS);
    let landCount = 0;
    for (let idx = 0; idx < N; idx++) {
      if (oceanPx[idx]) continue;
      landCount++;
      const lv = clampi((elevFlow[idx] * (LEVELS - 1)) | 0, 0, LEVELS - 1);
      count[lv]++;
      flow[idx] = 0.5 + veg[cellW[idx]] * 1.6; // rain weight: wetter cells shed more water
    }
    // Descending-elevation order via counting sort (level LEVELS-1 first).
    const start = new Int32Array(LEVELS);
    let acc = 0;
    for (let lv = LEVELS - 1; lv >= 0; lv--) {
      start[lv] = acc;
      acc += count[lv];
    }
    const order = new Int32Array(landCount);
    const cursor = start.slice();
    for (let idx = 0; idx < N; idx++) {
      if (oceanPx[idx]) continue;
      const lv = clampi((elevFlow[idx] * (LEVELS - 1)) | 0, 0, LEVELS - 1);
      order[cursor[lv]++] = idx;
    }
    // Route each land pixel's flow into its lowest neighbour (ocean = elevation −1, always the outlet).
    for (let oi = 0; oi < landCount; oi++) {
      const idx = order[oi];
      const x = idx % FW;
      const y = (idx / FW) | 0;
      const e = elevFlow[idx];
      const xl = x === 0 ? FW - 1 : x - 1;
      const xr = x + 1 === FW ? 0 : x + 1;
      const nb = [
        y * FW + xr,
        y * FW + xl,
        y > 0 ? idx - FW : -1,
        y < FH - 1 ? idx + FW : -1,
        y > 0 ? y * FW - FW + xr : -1,
        y > 0 ? y * FW - FW + xl : -1,
        y < FH - 1 ? y * FW + FW + xr : -1,
        y < FH - 1 ? y * FW + FW + xl : -1,
      ];
      let best = -1;
      let bestE = e;
      for (let k = 0; k < 8; k++) {
        const nidx = nb[k];
        if (nidx < 0) continue;
        const ne = oceanPx[nidx] ? -1 : elevFlow[nidx];
        if (ne < bestE) {
          bestE = ne;
          best = nidx;
        }
      }
      // Only accumulate into a land outlet; flow reaching the ocean simply exits at the river mouth.
      if (best >= 0 && !oceanPx[best]) flow[best] += flow[idx];
    }
    // Stamp channels: strength + width grow with accumulated flow (trunks read bold, brooks thin).
    const RIVER_MIN = 30;
    for (let oi = 0; oi < landCount; oi++) {
      const idx = order[oi];
      const f = flow[idx];
      if (f <= RIVER_MIN) continue;
      const s = smoothstep(RIVER_MIN, RIVER_MIN * 22, f);
      const rad = s > 0.55 ? 2 : s > 0.2 ? 1 : 0;
      const x = idx % FW;
      const y = (idx / FW) | 0;
      const inten = 0.5 + 0.5 * s;
      for (let dy = -rad; dy <= rad; dy++) {
        const yy = y + dy;
        if (yy < 0 || yy >= FH) continue;
        for (let dx = -rad; dx <= rad; dx++) {
          if (dx * dx + dy * dy > rad * rad + 1) continue;
          const xx = (x + dx + FW) % FW;
          const j = yy * FW + xx;
          if (oceanPx[j]) continue; // never paint river over open sea
          const fall = rad === 0 ? inten : inten * (1 - (Math.abs(dx) + Math.abs(dy)) / (2 * rad + 1));
          if (fall > riverStrength[j]) riverStrength[j] = fall;
        }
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
  const GX = FW / 18; // graticule spacing (≈18 columns × 9 rows, like the reference plate)
  const GY = FH / 9;

  for (let y = 0; y < FH; y++) {
    for (let x = 0; x < FW; x++) {
      const idx = y * FW + x;
      const c = cellW[idx];
      const oc = terrain ? oceanPx[idx] : 0; // per-pixel sea mask (organic coasts); cell mask for labels
      let r: number, g: number, b: number;

      if (terrain && oc) {
        // Ocean: bathymetric depth shading (shallow bright → abyssal dark) + a coastal shelf glow + a
        // subtle mottled texture. Depth = how far this pixel sits below the waterline, so open seas read
        // deep and continental shelves read pale — the hypsometric tint of a proper world map.
        const d = dist[idx];
        const shelf = d <= HALO ? 1 - d / (HALO + 1) : 0;
        const depth = waterline > 0 ? clamp01((waterline - elevPx[idx]) / waterline) : 0;
        const dk = 1 - depth * 0.42; // abyssal water up to ~42% darker than the shelf tone
        // Mottled, cloud-like ocean: two octaves of value noise for a printed-plate water tone.
        const mot = (noise(x >> 3, y >> 3, 1) - 0.5) * 0.1 + (noise(x, y, 5) - 0.5) * 0.05;
        const od0 = oceanDeep[0] * dk;
        const od1 = oceanDeep[1] * dk;
        const od2 = oceanDeep[2] * dk;
        r = od0 + (oceanShelf[0] - od0) * shelf;
        g = od1 + (oceanShelf[1] - od1) * shelf;
        b = od2 + (oceanShelf[2] - od2) * shelf;
        r += r * mot;
        g += g * mot;
        b += b * mot;
        // Dashed offshore territorial-water (maritime) boundary, ≈MARITIME_D px out from the coast.
        if (d >= MARITIME_D - 1 && d <= MARITIME_D && ((x + y) >> 2) % 3 === 0) {
          r = (r + MARITIME_LINE[0] * 2) / 3;
          g = (g + MARITIME_LINE[1] * 2) / 3;
          b = (b + MARITIME_LINE[2] * 2) / 3;
        }
      } else {
        // Land / data fill.
        r = landR[c];
        g = landG[c];
        b = landB[c];
        if (terrain) {
          const xr = x + 1 === FW ? 0 : x + 1;
          const ir = y * FW + xr;
          const cr = cellW[ir];
          const idd = y < FH - 1 ? idx + FW : idx;
          const cd = cellW[idd];
          // Coast + borders are read from the PER-PIXEL sea mask, so the coastline stroke follows the
          // organic warped waterline rather than the blocky cell edges.
          const coast = !!(oceanPx[ir] || oceanPx[idd]);
          // National borders are detected on ALL FOUR sides (not just right/down) so the stroke lands on
          // both sides of a frontier — a bolder ~2px line that makes each empire read as its own region.
          const xl = x === 0 ? FW - 1 : x - 1;
          const il = y * FW + xl;
          const cl = cellW[il];
          const iu = y > 0 ? idx - FW : idx;
          const cu = cellW[iu];
          const natBorder =
            (!oceanPx[ir] && owner[cr] !== owner[c]) ||
            (!oceanPx[idd] && owner[cd] !== owner[c]) ||
            (!oceanPx[il] && owner[cl] !== owner[c]) ||
            (!oceanPx[iu] && owner[cu] !== owner[c]);
          // Province subdivision: a finer-than-nation boundary inside the SAME territory.
          const provBorder =
            !coast && !natBorder && (provW[ir] !== provW[idx] || provW[idd] !== provW[idx]);
          // Per-province value jitter so neighbouring provinces of one nation read slightly apart.
          const pj = provinceJitter(provW[idx]) * 0.05;
          r += r * pj;
          g += g * pj;
          b += b * pj;
          const dl = dist[idx];
          if (coast) {
            r = COAST_LINE[0];
            g = COAST_LINE[1];
            b = COAST_LINE[2];
          } else if (natBorder) {
            // National border: a bold, dark sepia frontier line so empires read as distinct regions.
            r = r * 0.4 + COAST_LINE[0] * 0.34;
            g = g * 0.4 + COAST_LINE[1] * 0.34;
            b = b * 0.4 + COAST_LINE[2] * 0.34;
          } else if (provBorder) {
            // Province border: a faint, low-contrast subdivision line.
            r = r * 0.82 + PROVINCE_LINE[0] * 0.1;
            g = g * 0.82 + PROVINCE_LINE[1] * 0.1;
            b = b * 0.82 + PROVINCE_LINE[2] * 0.1;
          } else {
            // --- Interior land: SHADED RELIEF + MOUNTAINS + FORESTS (stipple) + coast halo + texture. ---

            const e = elevPx[idx];
            const xl = x === 0 ? FW - 1 : x - 1;
            const xr2 = x + 1 === FW ? 0 : x + 1;
            const eu = y > 0 ? elevPx[idx - FW] : e;
            const ed = y < FH - 1 ? elevPx[idx + FW] : e;
            // Slope toward the NW light ⇒ sun-facing slopes brighten, lee slopes fall into shadow.
            const slope = elevPx[y * FW + xl] - elevPx[y * FW + xr2] + (eu - ed);

            // GLOBAL HILLSHADE over ALL land (gentle) — gives every hill and valley dimensional depth,
            // not just the peaks, so the whole map reads as a lit relief surface.
            const baseShade = clampi(1 + slope * 1.5, 0.85, 1.18);
            r *= baseShade;
            g *= baseShade;
            b *= baseShade;

            // MOUNTAIN RANGES: brown rock tint + stronger relief from the REAL kernel orography (in
            // `elevP`), with snow on the highest peaks. Only genuinely high terrain reads as a range.
            const mount = smoothstep(0.72, 0.95, e);
            if (mount > 0) {
              const rock = mount * 0.55;
              r += (MOUNT_ROCK[0] - r) * rock;
              g += (MOUNT_ROCK[1] - g) * rock;
              b += (MOUNT_ROCK[2] - b) * rock;
              const peakShade = clampi(1 + slope * mount * 2.0, 0.72, 1.34);
              r *= peakShade;
              g *= peakShade;
              b *= peakShade;
              const snow = smoothstep(0.82, 0.93, e) * 0.78;
              if (snow > 0) {
                r += (MOUNT_SNOW[0] - r) * snow;
                g += (MOUNT_SNOW[1] - g) * snow;
                b += (MOUNT_SNOW[2] - b) * snow;
              }
            }

            // FORESTS: a sparse dark-green stipple whose density tracks the cell's vegetation (gpp), drawn
            // over ANY base (so forests read on unclaimed land AND inside nations). Suppressed on bare rock
            // peaks. The stipple is a coarse 2px hash dot so it reads as texture, not noise.
            const v = veg[c];
            if (v > 0.24 && mount < 0.6) {
              const fdot = noise(x >> 1, y >> 1, 3);
              if (fdot > 1 - Math.min(0.6, (v - 0.24) * 0.95)) {
                const fa = 0.5;
                r += (FOREST_DOT[0] - r) * fa;
                g += (FOREST_DOT[1] - g) * fa;
                b += (FOREST_DOT[2] - b) * fa;
              }
            }

            // Cream LAND HALO just inside the coast (antique land glow), fading inland.
            if (dl <= HALO_LAND) {
              const h = (1 - dl / (HALO_LAND + 1)) * 0.4;
              r += (LAND_HALO[0] - r) * h;
              g += (LAND_HALO[1] - g) * h;
              b += (LAND_HALO[2] - b) * h;
            }

            // Gentle interior paper texture.
            const t = noise(x, y, 2) * 0.04 - 0.02;
            r += r * t;
            g += g * t;
            b += b * t;
          }

          // POLITICAL OVERLAY: tint owned, non-coast land with a TRANSLUCENT nation colour, so the
          // physical terrain (relief, forests, province mesh) still reads THROUGH the territory instead
          // of being hidden by a flat fill. The coastline stroke is left untinted so coasts stay crisp.
          if (owner[c] >= 0 && !coast) {
            const cc = civColor(owner[c]);
            r += (cc[0] - r) * POLITICAL_OVERLAY_ALPHA;
            g += (cc[1] - g) * POLITICAL_OVERLAY_ALPHA;
            b += (cc[2] - b) * POLITICAL_OVERLAY_ALPHA;
          }

          // RIVERS on top of everything (terrain AND territory) — fresh water reads over any land,
          // tributaries thin and trunks bold, painted last so a nation tint never hides its rivers.
          if (hasRivers && !coast) {
            const rw = riverStrength[idx];
            if (rw > 0) {
              r += (riverColor[0] - r) * rw;
              g += (riverColor[1] - g) * rw;
              b += (riverColor[2] - b) * rw;
            }
          }
        }
      }

      // Full-map GRATICULE (faint lat/long lines over BOTH land and sea, like the reference plate).
      if (terrain && (x % GX < 1 || y % GY < 1)) {
        const a = oc ? 0.26 : 0.1; // a touch stronger over water; faint over the busier land biomes
        r += (GRATICULE[0] - r) * a;
        g += (GRATICULE[1] - g) * a;
        b += (GRATICULE[2] - b) * a;
      }

      // Uniform PAPER GRAIN over everything (the printed-plate finish) — a tiny per-pixel modulation.
      if (terrain) {
        const grain = (noise(x, y, 9) - 0.5) * 0.05;
        r += r * grain;
        g += g * grain;
        b += b * grain;
      }

      const o = idx * 4;
      buf[o] = clampi(r, 0, 255);
      buf[o + 1] = clampi(g, 0, 255);
      buf[o + 2] = clampi(b, 0, 255);
      buf[o + 3] = 255;
    }
  }
  ctx.putImageData(img, 0, 0);

  return {
    canvas,
    labels: terrain ? buildLabels(geometry, owner, isOcean) : [],
    solvent,
    facts: { hasOcean: anyOcean, hasIce: anyIce, hasNations: anyNation, differentiated: oroScale > 0 },
    hit: terrain ? { cellW, owner, oceanPx } : null,
  };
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

// Honest Surface legend: built from what the frame ACTUALLY painted (SurfaceFacts), so no swatch is
// shown for a feature that never appears. Oceans are named by the world's real liquid solvent, not a
// generic "Ocean"; ice and nation swatches drop out on worlds without them.
export function surfaceLegend(facts: SurfaceFacts, solvent: Solvent | null): Array<{ color: RGB; label: string }> {
  const items: Array<{ color: RGB; label: string }> = [];
  if (facts.hasOcean) {
    // Name the sea by its liquid solvent (Water / Ammonia / Methane …); fall back to a neutral label.
    items.push({ color: solvent ? solvent.deep : OCEAN_DEEP, label: solvent ? solvent.name : "Seas" });
  }
  items.push({ color: LAND_GREEN, label: facts.differentiated ? "Land" : "Land (undifferentiated)" });
  if (facts.hasIce) items.push({ color: LAND_ICE, label: "Ice" });
  if (facts.hasNations) items.push({ color: civColor(0), label: "Nations" });
  return items;
}

// Legacy static legend (fallback for callers without a rendered frame). Prefer surfaceLegend().
export const SURFACE_LEGEND: Array<{ color: RGB; label: string }> = [
  { color: OCEAN_DEEP, label: "Ocean" },
  { color: LAND_TAN, label: "Land" },
  { color: LAND_ICE, label: "Ice" },
  { color: [224, 160, 122], label: "Nations" },
];
