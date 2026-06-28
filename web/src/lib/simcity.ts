// SimCity-style renderer for the world map. The planet's per-cell fields are classified onto a tile
// grid (terrain kind or civilization development level), then painted PER PIXEL into an ImageData
// buffer using *global* pixel coordinates — so city streets, blocks and buildings run continuously
// across tile boundaries and read as real gridded cities (zoned residential / commercial / industrial,
// with sidewalks, parks and twinkling windows) rather than repeated stamps. Nearest-neighbour
// upscaled by CSS for crisp fat pixels. Pure Canvas2D — no GPU.

import type { Geometry, PerCellMapRenderLine } from "../feed/types";
import { extent } from "./format";

// ---- Resolution ------------------------------------------------------------------------------

export const COLS = 144;
export const ROWS = 72; // 2:1 equirectangular; ~matches the kernel's default 10k-cell grid
const PXT = 7; // source pixels per tile
export const SRC_W = COLS * PXT;
export const SRC_H = ROWS * PXT;
export const NFRAMES = 4;

// Tile kinds.
export const K = {
  DEEP: 0,
  SEA: 1,
  COAST: 2,
  GRASS: 3,
  FOREST: 4,
  DIRT: 5,
  HILLS: 6,
  SNOW: 7,
  TUNDRA: 8,
  CITY1: 9, // village
  CITY2: 10, // town
  CITY3: 11, // city
} as const;

type RGB = [number, number, number];

// ---- Palette (EGA/VGA-ish) -------------------------------------------------------------------

const P: Record<string, RGB> = {
  deepA: [10, 26, 92],
  deepB: [16, 40, 120],
  seaA: [22, 64, 152],
  seaB: [40, 96, 188],
  wave: [128, 178, 236],
  sand: [202, 172, 92],
  sandLt: [226, 202, 132],
  grassA: [46, 134, 52],
  grassB: [62, 160, 66],
  grassDk: [28, 102, 40],
  woodA: [28, 96, 36],
  woodB: [18, 70, 26],
  rock: [142, 142, 142],
  rockDk: [92, 92, 92],
  rockLt: [202, 202, 206],
  snow: [232, 238, 244],
  snowDk: [192, 204, 216],
  ice: [150, 196, 224],
  tundra: [142, 152, 120],
  dirtA: [152, 106, 54],
  dirtB: [122, 84, 42],
  road: [58, 58, 66],
  roadLine: [168, 168, 96],
  sidewalk: [120, 122, 130],
  resWall: [180, 122, 98],
  resRoof: [150, 60, 52],
  comWall: [118, 150, 192],
  comRoof: [66, 88, 150],
  indWall: [184, 170, 96],
  indRoof: [140, 120, 58],
  win: [255, 234, 122],
  winDk: [74, 70, 44],
  park: [40, 142, 54],
  parkDk: [26, 110, 42],
};

// Legend swatches.
export const SC_LEGEND: Array<{ color: RGB; label: string }> = [
  { color: P.seaB, label: "Water" },
  { color: P.grassB, label: "Land" },
  { color: P.woodA, label: "Woods" },
  { color: P.sand, label: "Coast" },
  { color: P.rock, label: "Hills" },
  { color: P.snow, label: "Snow" },
  { color: P.resRoof, label: "City" },
];

// ---- Deterministic value noise ---------------------------------------------------------------

function noise(x: number, y: number, s: number): number {
  let h = (Math.imul(x + 1, 374761393) + Math.imul(y + 1, 668265263) + Math.imul(s + 1, 362437)) | 0;
  h = (h ^ (h >>> 13)) >>> 0;
  h = Math.imul(h, 1274126177) >>> 0;
  return (h & 1023) / 1023;
}

// ---- Per-pixel painters (write into a shared scratch to avoid per-pixel allocation) -----------

const OUT: RGB = [0, 0, 0];
function set(c: RGB): RGB {
  OUT[0] = c[0];
  OUT[1] = c[1];
  OUT[2] = c[2];
  return OUT;
}

function terrainPixel(kind: number, gx: number, gy: number, frame: number): RGB {
  const n = noise(gx, gy, 1);
  switch (kind) {
    case K.DEEP:
    case K.SEA: {
      const a = kind === K.DEEP ? P.deepA : P.seaA;
      const b = kind === K.DEEP ? P.deepB : P.seaB;
      if ((gx + gy * 2 + frame * 2) % 11 < 1 && n > 0.4) return set(P.wave);
      return set(n > 0.5 ? a : b);
    }
    case K.COAST:
      return set(n < 0.2 ? P.dirtA : n > 0.82 ? P.sandLt : P.sand);
    case K.GRASS:
      return set(n < 0.16 ? P.grassDk : n > 0.86 ? P.grassB : P.grassA);
    case K.FOREST: {
      // clumpy canopy on a coarse sub-grid → reads as woods, not flat green
      const c = noise((gx / 3) | 0, (gy / 3) | 0, 2);
      if (c > 0.62) return set(n > 0.6 ? P.woodA : P.woodB);
      return set(n < 0.2 ? P.woodB : P.grassDk);
    }
    case K.DIRT:
      return set(n < 0.18 ? P.dirtB : n > 0.84 ? P.sandLt : P.dirtA);
    case K.HILLS: {
      if (n > 0.9) return set(P.snow);
      if (n > 0.7) return set(P.rockLt);
      return set(n < 0.3 ? P.rockDk : P.rock);
    }
    case K.SNOW:
      if (n > 0.92) return set(P.ice);
      return set(n < 0.2 ? P.snowDk : P.snow);
    case K.TUNDRA:
      return set(n < 0.25 ? P.grassDk : n > 0.8 ? P.snowDk : P.tundra);
    default:
      return set(P.grassA);
  }
}

function cityPixel(level: number, gx: number, gy: number, frame: number): RGB {
  const RS = 6; // street period (block + road)
  const rx = gx % RS;
  const ry = gy % RS;
  const bx = (gx / RS) | 0;
  const by = (gy / RS) | 0;

  // Sparser development for villages/towns: some blocks stay green fields.
  const built = noise(bx, by, 7) < 0.32 + level * 0.26;
  if (!built && (rx !== 0 && ry !== 0)) {
    const g = noise(gx, gy, 9);
    return set(g < 0.18 ? P.grassDk : g > 0.85 ? P.grassB : P.grassA);
  }

  // Streets, with a dashed centre line.
  if (rx === 0 || ry === 0) {
    if ((rx === 0 && ry % 2 === 0) || (ry === 0 && rx % 2 === 0)) return set(P.roadLine);
    return set(P.road);
  }
  // Sidewalk ring just inside the road.
  if (rx === 1 || ry === 1) return set(P.sidewalk);

  // Some blocks are parks.
  const z = noise(bx, by, 1);
  if (z < 0.12) return set(noise(gx, gy, 3) > 0.7 ? P.park : P.parkDk);

  // Zone → building.
  let wall: RGB, roof: RGB;
  if (z < 0.46) {
    wall = P.resWall;
    roof = P.resRoof;
  } else if (z < 0.78) {
    wall = P.comWall;
    roof = P.comRoof;
  } else {
    wall = P.indWall;
    roof = P.indRoof;
  }
  if (ry === 2) return set(roof); // roof eave
  // Window lattice; lit windows twinkle, denser in bigger cities.
  if (rx % 2 === 1 && ry % 2 === 1) {
    const lit = noise(gx, gy, frame * 5 + 1) > 0.64 - level * 0.12;
    return set(lit ? P.win : P.winDk);
  }
  return set(wall);
}

// ---- Project the planet onto the tile grid ---------------------------------------------------

export interface TileModel {
  kind: Uint8Array; // per tile (COLS*ROWS)
  cell: Int32Array; // representative world-cell index per tile (-1 none)
}

export function buildTileModel(geometry: Geometry, map: PerCellMapRenderLine): TileModel {
  const n = geometry.n_cells;
  const cell = new Int32Array(COLS * ROWS).fill(-1);
  const inf = map.influence_peak;

  for (let i = 0; i < n; i++) {
    const tx = Math.min(COLS - 1, Math.max(0, Math.floor(((geometry.lon[i] + 180) / 360) * COLS)));
    const ty = Math.min(ROWS - 1, Math.max(0, Math.floor(((90 - geometry.lat[i]) / 180) * ROWS)));
    const idx = ty * COLS + tx;
    const cur = cell[idx];
    if (cur < 0) cell[idx] = i;
    else {
      const curCity = inf[cur] > 0;
      const newCity = inf[i] > 0;
      if (newCity && !curCity) cell[idx] = i;
      else if (newCity && curCity) {
        if (inf[i] > inf[cur]) cell[idx] = i;
      } else if (!newCity && !curCity) cell[idx] = i;
    }
  }

  // Dilate to fill empty tiles (longitude wraps).
  let empties = countEmpty(cell);
  for (let pass = 0; pass < 160 && empties > 0; pass++) {
    const next = cell.slice();
    for (let ty = 0; ty < ROWS; ty++)
      for (let tx = 0; tx < COLS; tx++) {
        const idx = ty * COLS + tx;
        if (cell[idx] >= 0) continue;
        const cand = [
          cell[ty * COLS + ((tx + 1) % COLS)],
          cell[ty * COLS + ((tx - 1 + COLS) % COLS)],
          ty > 0 ? cell[(ty - 1) * COLS + tx] : -1,
          ty < ROWS - 1 ? cell[(ty + 1) * COLS + tx] : -1,
        ];
        for (const c of cand)
          if (c >= 0) {
            next[idx] = c;
            break;
          }
      }
    cell.set(next);
    empties = countEmpty(cell);
  }

  // Classify.
  const [tLo, tHi] = extent(map.surface_temp);
  const [gLo, gHi] = extent(map.gpp);
  const [mLo, mHi] = extent(map.mineral_stocks);
  const [sLo, sHi] = extent(map.sea_level);
  const tSpan = tHi - tLo;
  const gSpan = gHi - gLo;
  const mSpan = mHi - mLo;
  const sSpan = sHi - sLo;
  let infMax = 0;
  for (let i = 0; i < n; i++) if (inf[i] > infMax) infMax = inf[i];
  const nrm = (v: number, lo: number, span: number) => (span <= 0 ? 0.5 : clamp01((v - lo) / span));

  const kind = new Uint8Array(COLS * ROWS);
  for (let idx = 0; idx < cell.length; idx++) {
    const i = cell[idx];
    if (i < 0) {
      kind[idx] = K.DEEP;
      continue;
    }
    if (inf[i] > 0) {
      const r = infMax > 0 ? inf[i] / infMax : 0;
      kind[idx] = r < 0.34 ? K.CITY1 : r < 0.67 ? K.CITY2 : K.CITY3;
      continue;
    }
    const t = nrm(map.surface_temp[i], tLo, tSpan);
    const g = nrm(map.gpp[i], gLo, gSpan);
    const m = nrm(map.mineral_stocks[i], mLo, mSpan);
    const ocean = map.sea_level[i] > map.continental_area[i];
    if (ocean) {
      if (t < 0.12) kind[idx] = K.SNOW;
      else kind[idx] = nrm(map.sea_level[i], sLo, sSpan) > 0.6 ? K.DEEP : K.SEA;
    } else if (t < 0.16) kind[idx] = K.SNOW;
    else if (t < 0.32) kind[idx] = K.TUNDRA;
    else if (m > 0.88) kind[idx] = K.HILLS;
    else if (t > 0.72 && g < 0.3) kind[idx] = K.DIRT;
    else if (g > 0.62) kind[idx] = K.FOREST;
    else kind[idx] = K.GRASS;
  }

  // Coastline pass.
  const isWater = (k: number) => k === K.DEEP || k === K.SEA;
  const isCity = (k: number) => k >= K.CITY1;
  const coastal = kind.slice();
  for (let ty = 0; ty < ROWS; ty++)
    for (let tx = 0; tx < COLS; tx++) {
      const idx = ty * COLS + tx;
      const k = kind[idx];
      if (isWater(k) || isCity(k) || k === K.SNOW) continue;
      const nb = [
        kind[ty * COLS + ((tx + 1) % COLS)],
        kind[ty * COLS + ((tx - 1 + COLS) % COLS)],
        ty > 0 ? kind[(ty - 1) * COLS + tx] : K.GRASS,
        ty < ROWS - 1 ? kind[(ty + 1) * COLS + tx] : K.GRASS,
      ];
      if (nb.some(isWater)) coastal[idx] = K.COAST;
    }

  return { kind: coastal, cell };
}

// ---- Paint the whole world into an ImageData buffer ------------------------------------------

/**
 * Fill `buf` (RGBA, SRC_W*SRC_H) for the given frame. When `dataRGB` is supplied (per-tile r,g,b
 * triples for an analytical layer) every pixel takes its tile's colour; otherwise terrain/city
 * pixels are painted procedurally.
 */
export function paintWorld(
  buf: Uint8ClampedArray,
  model: TileModel,
  frame: number,
  dataRGB: Uint8Array | null,
): void {
  for (let gy = 0; gy < SRC_H; gy++) {
    const ty = (gy / PXT) | 0;
    const rowT = ty * COLS;
    const rowP = gy * SRC_W;
    for (let gx = 0; gx < SRC_W; gx++) {
      const idx = rowT + ((gx / PXT) | 0);
      let col: RGB;
      if (dataRGB) {
        const c = idx * 3;
        OUT[0] = dataRGB[c];
        OUT[1] = dataRGB[c + 1];
        OUT[2] = dataRGB[c + 2];
        col = OUT;
      } else {
        const k = model.kind[idx];
        col = k >= K.CITY1 ? cityPixel(k - K.CITY1 + 1, gx, gy, frame) : terrainPixel(k, gx, gy, frame);
      }
      const o = (rowP + gx) * 4;
      buf[o] = col[0];
      buf[o + 1] = col[1];
      buf[o + 2] = col[2];
      buf[o + 3] = 255;
    }
  }
}

function countEmpty(a: Int32Array): number {
  let c = 0;
  for (let i = 0; i < a.length; i++) if (a[i] < 0) c++;
  return c;
}

function clamp01(v: number): number {
  return v < 0 ? 0 : v > 1 ? 1 : v;
}
