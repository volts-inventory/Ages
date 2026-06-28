// The Surface compositor: paint a believable top-down planet from the per-cell surface fields, and
// overlay civilization territory so you can see WHERE civilizations are forming.
//
// Land vs ocean comes from continental crust vs sea level; land is shaded into biomes by temperature
// (ice → tundra → temperate → tropical) and productivity (arid → lush); oceans by depth, with sea ice
// where frozen. Wherever the kernel reports civilization influence on a cell, that cell is tinted
// toward a warm "settlement" gold scaled by the influence strength — the civ footprint on the map.
//
// Note: until the tectonic engine differentiates `continental_area`/`sea_level` (deep time), the whole
// surface reads as one frozen-to-temperate landmass banded by climate — an honest view of a young
// world. As continents and civilizations emerge, oceans and territory appear automatically.

import type { PerCellMapRenderLine } from "../feed/types";
import type { RGB } from "./colormap";
import { extent } from "./format";
import type { MapLayer } from "./mapLayer";

function mix(a: RGB, b: RGB, t: number): RGB {
  const k = t < 0 ? 0 : t > 1 ? 1 : t;
  return [
    Math.round(a[0] + (b[0] - a[0]) * k),
    Math.round(a[1] + (b[1] - a[1]) * k),
    Math.round(a[2] + (b[2] - a[2]) * k),
  ];
}

function norm(v: number, lo: number, span: number): number {
  if (span <= 0) return 0.5;
  const t = (v - lo) / span;
  return t < 0 ? 0 : t > 1 ? 1 : t;
}

// Biome palette.
const ICE: RGB = [228, 236, 245];
const SEA_ICE: RGB = [202, 220, 234];
const TUNDRA: RGB = [122, 130, 108];
const STEPPE: RGB = [156, 152, 100];
const FOREST: RGB = [54, 104, 56];
const JUNGLE: RGB = [30, 96, 44];
const DESERT: RGB = [204, 184, 130];
const OCEAN_DEEP: RGB = [9, 26, 70];
const OCEAN_SHALLOW: RGB = [38, 110, 160];
const CIV: RGB = [250, 200, 96]; // warm settlement gold

export function makeSurfaceLayer(map: PerCellMapRenderLine): MapLayer {
  const [tLo, tHi] = extent(map.surface_temp);
  const [gLo, gHi] = extent(map.gpp);
  const [sLo, sHi] = extent(map.sea_level);
  const tSpan = tHi - tLo;
  const gSpan = gHi - gLo;
  const sSpan = sHi - sLo;
  // Civilization influence is a small-magnitude field early on, so normalize the territory tint to
  // the frame's own peak — a claimed cell reads as clear settlement gold regardless of absolute scale.
  const infMax = map.influence_peak.reduce((m, v) => (v > m ? v : m), 0);

  function biome(i: number): RGB {
    const cont = map.continental_area[i];
    const sea = map.sea_level[i];
    // Gamma-lift the temperature so a mostly-cold young world still reveals its climate bands.
    const t = Math.pow(norm(map.surface_temp[i], tLo, tSpan), 0.6);
    const g = norm(map.gpp[i], gLo, gSpan);

    // Ocean where water stands above the continental crust.
    if (sea > cont) {
      if (t < 0.12) return SEA_ICE;
      return mix(OCEAN_SHALLOW, OCEAN_DEEP, norm(sea, sLo, sSpan));
    }
    // Land biomes by temperature, lushness from productivity.
    if (t < 0.2) return ICE;
    if (t < 0.4) return mix(ICE, TUNDRA, (t - 0.2) / 0.2);
    if (t < 0.72) return mix(STEPPE, FOREST, g);
    return mix(DESERT, JUNGLE, g);
  }

  const colorAt = (i: number): RGB => {
    const base = biome(i);
    const influence = map.influence_peak[i]; // civilization footprint on this cell
    if (influence > 0) {
      // Strong, scale-free settlement tint: claimed cells read clearly as territory, with civ cores
      // (higher influence) hotter than frontiers.
      const f = infMax > 0 ? 0.5 + 0.4 * (influence / infMax) : 0.7;
      return mix(base, CIV, f);
    }
    return base;
  };

  return {
    label: "Surface",
    colorAt,
    legend: {
      kind: "swatches",
      items: [
        { color: OCEAN_DEEP, label: "Ocean" },
        { color: FOREST, label: "Land" },
        { color: DESERT, label: "Arid" },
        { color: ICE, label: "Ice" },
        { color: CIV, label: "Civilization" },
      ],
    },
  };
}
