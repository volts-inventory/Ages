// SimCity (1989, MS-DOS) tile engine for the world map. The planet's per-cell fields are projected
// onto a low-resolution square-tile grid; each tile is classified into a terrain kind (water, grass,
// woods, dirt, hills, snow, coast) or a civilization development level (village → town → city), then
// painted from a hand-built pixel-art atlas in a chunky EGA/VGA palette. Pure Canvas2D, nearest-
// neighbour upscaled for crisp fat pixels — no GPU. Water shimmers and city windows blink across a
// few animation frames, so the map reads as a living, old-school city-sim board.

import type { Geometry, PerCellMapRenderLine } from "../feed/types";
import { extent } from "./format";

// ---- Grid + atlas geometry -------------------------------------------------------------------

export const COLS = 80;
export const ROWS = 40; // 2:1 equirectangular
export const TILE = 14; // sprite size in source pixels (upscaled by CSS, image-rendering: pixelated)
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
  CITY1: 9,
  CITY2: 10,
  CITY3: 11,
} as const;
const NKINDS = 12;

// ---- The classic palette ---------------------------------------------------------------------

const C = {
  deepBlue: "#0a1a6e",
  blue: "#16379e",
  blueLt: "#2f63c8",
  blueHi: "#7fb0e8",
  sand: "#c8a850",
  sandLt: "#e6cc7e",
  grass: "#2c8c2c",
  grassLt: "#52c44a",
  grassDk: "#1c6c22",
  forest: "#1a5a1c",
  forestDk: "#0c3a10",
  trunk: "#7a4a1a",
  dirt: "#a06a32",
  dirtDk: "#6e4622",
  rock: "#8c8c8c",
  rockDk: "#565656",
  rockLt: "#c4c4c4",
  snow: "#e8eef4",
  snowDk: "#bcc8d6",
  tundra: "#8e9678",
  roof: "#b03028",
  roofDk: "#7c2018",
  wall: "#bcbcbc",
  wallDk: "#888888",
  win: "#ffe85a",
  winOff: "#3a3a28",
  road: "#3c3c3c",
  roadLn: "#9a9a9a",
  concrete: "#9aa0a4",
};

// Legend swatches (RGB) used by the map legend.
export const SC_LEGEND: Array<{ color: [number, number, number]; label: string }> = [
  { color: [22, 55, 158], label: "Water" },
  { color: [44, 140, 44], label: "Land" },
  { color: [26, 90, 28], label: "Woods" },
  { color: [200, 168, 80], label: "Coast" },
  { color: [140, 140, 140], label: "Hills" },
  { color: [232, 238, 244], label: "Snow" },
  { color: [176, 48, 40], label: "City" },
];

// ---- Deterministic value noise (stable pixel texture) ----------------------------------------

function noise(x: number, y: number, s: number): number {
  let h = (Math.imul(x + 1, 374761393) + Math.imul(y + 1, 668265263) + Math.imul(s + 1, 362437)) | 0;
  h = (h ^ (h >>> 13)) >>> 0;
  h = Math.imul(h, 1274126177) >>> 0;
  return (h & 1023) / 1023;
}

// ---- Pixel-art atlas -------------------------------------------------------------------------

export interface Atlas {
  canvas: HTMLCanvasElement;
  tile: number;
}

let ATLAS: Atlas | null = null;

export function getAtlas(): Atlas {
  if (ATLAS) return ATLAS;
  const canvas = document.createElement("canvas");
  canvas.width = NKINDS * TILE;
  canvas.height = NFRAMES * TILE;
  const ctx = canvas.getContext("2d")!;
  ctx.imageSmoothingEnabled = false;

  for (let f = 0; f < NFRAMES; f++) {
    for (let k = 0; k < NKINDS; k++) {
      paint(ctx, k, f, k * TILE, f * TILE);
    }
  }
  ATLAS = { canvas, tile: TILE };
  return ATLAS;
}

function paint(ctx: CanvasRenderingContext2D, kind: number, frame: number, ox: number, oy: number) {
  const px = (x: number, y: number, color: string) => {
    if (x < 0 || y < 0 || x >= TILE || y >= TILE) return;
    ctx.fillStyle = color;
    ctx.fillRect(ox + x, oy + y, 1, 1);
  };
  const fill = (color: string) => {
    ctx.fillStyle = color;
    ctx.fillRect(ox, oy, TILE, TILE);
  };
  const speckle = (a: string, b: string, lo = 0.14, hi = 0.88, seed = 1) => {
    for (let y = 0; y < TILE; y++)
      for (let x = 0; x < TILE; x++) {
        const r = noise(x, y, seed);
        if (r < lo) px(x, y, a);
        else if (r > hi) px(x, y, b);
      }
  };

  switch (kind) {
    case K.DEEP:
    case K.SEA: {
      const base = kind === K.DEEP ? C.deepBlue : C.blue;
      fill(base);
      // Animated wave crests: diagonal dashes that march with the frame.
      for (let y = 0; y < TILE; y++)
        for (let x = 0; x < TILE; x++) {
          if ((x + y * 2 + frame * 3) % 7 === 0) px(x, y, C.blueLt);
          if ((x * 2 - y + frame * 3) % 11 === 0 && noise(x, y, 5) > 0.6) px(x, y, C.blueHi);
        }
      break;
    }
    case K.COAST:
      fill(C.sand);
      speckle(C.dirt, C.sandLt, 0.12, 0.8, 3);
      // a damp lower edge
      for (let x = 0; x < TILE; x++) if (noise(x, 0, 9) > 0.4) px(x, TILE - 1, C.blueLt);
      break;
    case K.GRASS:
      fill(C.grass);
      speckle(C.grassDk, C.grassLt, 0.16, 0.86, 2);
      break;
    case K.FOREST: {
      fill(C.grassDk);
      speckle(C.forestDk, C.grass, 0.2, 0.92, 7);
      // scatter little trees
      const n = 5;
      for (let t = 0; t < n; t++) {
        const cx = 2 + Math.floor(noise(t, 1, 11) * (TILE - 4));
        const cy = 2 + Math.floor(noise(t, 2, 13) * (TILE - 5));
        px(cx, cy + 2, C.trunk);
        px(cx, cy - 1, C.forest);
        px(cx - 1, cy, C.forestDk);
        px(cx, cy, C.forest);
        px(cx + 1, cy, C.forestDk);
        px(cx, cy + 1, C.forest);
      }
      break;
    }
    case K.DIRT:
      fill(C.dirt);
      speckle(C.dirtDk, C.sandLt, 0.16, 0.84, 4);
      break;
    case K.HILLS: {
      fill(C.dirt);
      speckle(C.dirtDk, C.sandLt, 0.16, 0.86, 6);
      // two earthy mountain humps with snowy caps
      const peaks = [
        [Math.floor(TILE * 0.32), TILE - 2, 5],
        [Math.floor(TILE * 0.66), TILE - 2, 4],
      ];
      for (const [cx, baseY, h] of peaks) {
        for (let r = 0; r < h; r++) {
          const yy = baseY - r;
          for (let x = cx - r; x <= cx + r; x++) px(x, yy, x < cx ? C.dirtDk : C.rockDk);
          px(cx, yy, r > h - 2 ? C.snow : C.rockLt);
        }
      }
      break;
    }
    case K.SNOW:
      fill(C.snow);
      speckle(C.snowDk, C.snow, 0.18, 0.85, 8);
      for (let i = 0; i < 4; i++) {
        const x = Math.floor(noise(i, 3, 17) * TILE);
        const y = Math.floor(noise(i, 4, 19) * TILE);
        px(x, y, C.blueHi);
      }
      break;
    case K.TUNDRA:
      fill(C.tundra);
      speckle(C.grassDk, C.snowDk, 0.2, 0.82, 5);
      break;
    case K.CITY1: {
      // village: grass with one cottage + a hut
      fill(C.grass);
      speckle(C.grassDk, C.grassLt, 0.16, 0.9, 2);
      house(px, 4, 5, 5, 4);
      hut(px, TILE - 5, TILE - 5);
      break;
    }
    case K.CITY2: {
      // town: green lots, crossroads, several red-roofed houses
      fill(C.grass);
      speckle(C.grassDk, C.grass, 0.14, 0.9, 4);
      const mid = Math.floor(TILE / 2);
      for (let x = 0; x < TILE; x++) px(x, mid, C.road);
      for (let y = 0; y < TILE; y++) px(mid, y, C.road);
      house(px, 1, 2, 4, 3);
      house(px, TILE - 5, 2, 4, 3);
      house(px, 1, mid + 2, 4, 3);
      house(px, TILE - 5, mid + 2, 4, 3);
      break;
    }
    case K.CITY3: {
      // city: dense colourful downtown — roads, blocks with coloured rooftops, blinking windows
      fill(C.road);
      const roofs = ["#c83028", "#2a86a0", "#c88a20", "#8a4ab0"]; // red, teal, amber, violet
      let bi = 0;
      for (let by = 1; by < TILE - 1; by += 4)
        for (let bx = 1; bx < TILE - 1; bx += 4) {
          const w = Math.min(3, TILE - 1 - bx);
          const h = Math.min(3, TILE - 1 - by);
          const roof = roofs[(bx + by + bi) % roofs.length];
          bi++;
          for (let y = 0; y < h; y++)
            for (let x = 0; x < w; x++) {
              const lit = noise(bx + x, by + y, frame * 7 + 1) > 0.42;
              px(bx + x, by + y, y === 0 ? roof : lit ? C.win : C.wall);
            }
        }
      break;
    }
    default:
      fill(C.grass);
  }
}

type Px = (x: number, y: number, color: string) => void;

function house(px: Px, x: number, y: number, w: number, h: number) {
  for (let j = 0; j < h; j++)
    for (let i = 0; i < w; i++) px(x + i, y + j, C.wall);
  for (let i = 0; i < w; i++) {
    px(x + i, y, C.roofDk);
    px(x + i, y - 1, C.roof);
  }
  // a window
  px(x + 1, y + Math.max(1, h - 2), C.win);
}

function hut(px: Px, x: number, y: number) {
  px(x, y, C.roof);
  px(x + 1, y, C.roof);
  px(x, y + 1, C.wallDk);
  px(x + 1, y + 1, C.win);
}

// ---- Project the planet onto the tile grid ---------------------------------------------------

export interface TileModel {
  cols: number;
  rows: number;
  kind: Uint8Array; // terrain/city kind per tile
  dev: Uint8Array; // civ development level 0..3 (city tiles)
  cell: Int32Array; // representative world-cell index per tile (-1 none) — used by data layers
}

export function buildTileModel(geometry: Geometry, map: PerCellMapRenderLine): TileModel {
  const n = geometry.n_cells;
  const cell = new Int32Array(COLS * ROWS).fill(-1);
  const inf = map.influence_peak;

  // Forward-scatter every world cell to its tile; cities win ties so settlements never vanish.
  for (let i = 0; i < n; i++) {
    const tx = Math.min(COLS - 1, Math.max(0, Math.floor(((geometry.lon[i] + 180) / 360) * COLS)));
    const ty = Math.min(ROWS - 1, Math.max(0, Math.floor(((90 - geometry.lat[i]) / 180) * ROWS)));
    const idx = ty * COLS + tx;
    const cur = cell[idx];
    if (cur < 0) {
      cell[idx] = i;
    } else {
      const curCity = inf[cur] > 0;
      const newCity = inf[i] > 0;
      if (newCity && !curCity) cell[idx] = i;
      else if (newCity && curCity) {
        if (inf[i] > inf[cur]) cell[idx] = i;
      } else if (!newCity && !curCity) cell[idx] = i;
    }
  }

  // Dilate to fill empty tiles from nearest neighbours (longitude wraps).
  let empties = countEmpty(cell);
  for (let pass = 0; pass < 96 && empties > 0; pass++) {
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

  // Classify each tile.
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
  const dev = new Uint8Array(COLS * ROWS);
  for (let idx = 0; idx < cell.length; idx++) {
    const i = cell[idx];
    if (i < 0) {
      kind[idx] = K.DEEP;
      continue;
    }
    if (inf[i] > 0) {
      const r = infMax > 0 ? inf[i] / infMax : 0;
      const lvl = r < 0.34 ? 1 : r < 0.67 ? 2 : 3;
      dev[idx] = lvl;
      kind[idx] = lvl === 1 ? K.CITY1 : lvl === 2 ? K.CITY2 : K.CITY3;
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

  // Coastline pass: land tiles bordering water become sandy coast (skip cities).
  const isWater = (k: number) => k === K.DEEP || k === K.SEA;
  const isCity = (k: number) => k === K.CITY1 || k === K.CITY2 || k === K.CITY3;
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

  return { cols: COLS, rows: ROWS, kind: coastal, dev, cell };
}

function countEmpty(a: Int32Array): number {
  let c = 0;
  for (let i = 0; i < a.length; i++) if (a[i] < 0) c++;
  return c;
}

function clamp01(v: number): number {
  return v < 0 ? 0 : v > 1 ? 1 : v;
}
