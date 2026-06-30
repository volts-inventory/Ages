// A map layer abstraction: a per-cell color function plus a legend descriptor. Single-field layers
// (temperature, productivity, …) are colormap ramps over one field; the Surface layer is a composite
// biome painter (see surface.ts). The WorldMap renderer just calls `colorAt(i)` per cell.

import type { RGB } from "./colormap";
import { extent } from "./format";

export type Legend =
  | { kind: "ramp"; colormap: (t: number) => RGB; lo: number; hi: number; unit?: string }
  | { kind: "swatches"; items: Array<{ color: RGB; label: string }> };

export interface MapLayer {
  label: string;
  colorAt: (i: number) => RGB;
  legend: Legend;
}

/** Build a single-field ramp layer: normalize `values` to [0,1] and run them through a colormap. */
export function fieldLayer(opts: {
  label: string;
  values: number[];
  colormap: (t: number) => RGB;
  unit?: string;
  domain?: [number, number];
}): MapLayer {
  const [lo, hi] = opts.domain ?? extent(opts.values);
  const span = hi - lo;
  return {
    label: opts.label,
    colorAt: (i) => opts.colormap(span <= 0 ? 0.5 : (opts.values[i] - lo) / span),
    legend: { kind: "ramp", colormap: opts.colormap, lo, hi, unit: opts.unit },
  };
}
