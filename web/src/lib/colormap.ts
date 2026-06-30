// Colormaps for the world map layers. Each ramp maps a normalized t in [0,1] to an [r,g,b] triple.

export type RGB = [number, number, number];

function lerp(a: number, b: number, t: number): number {
  return a + (b - a) * t;
}

function ramp(stops: Array<[number, RGB]>): (t: number) => RGB {
  return (t: number) => {
    const x = Math.max(0, Math.min(1, t));
    for (let i = 1; i < stops.length; i++) {
      const [p1, c1] = stops[i];
      if (x <= p1) {
        const [p0, c0] = stops[i - 1];
        const f = p1 === p0 ? 0 : (x - p0) / (p1 - p0);
        return [
          Math.round(lerp(c0[0], c1[0], f)),
          Math.round(lerp(c0[1], c1[1], f)),
          Math.round(lerp(c0[2], c1[2], f)),
        ];
      }
    }
    return stops[stops.length - 1][1];
  };
}

// Perceptual-ish thermal ramp (deep blue -> teal -> yellow -> red).
export const thermal = ramp([
  [0.0, [12, 24, 80]],
  [0.25, [16, 110, 160]],
  [0.5, [40, 170, 130]],
  [0.7, [220, 200, 70]],
  [1.0, [200, 50, 40]],
]);

// Viridis-like (dark purple -> green -> yellow).
export const viridis = ramp([
  [0.0, [68, 1, 84]],
  [0.33, [59, 82, 139]],
  [0.66, [33, 145, 140]],
  [0.85, [94, 201, 98]],
  [1.0, [253, 231, 37]],
]);

// Land/sea terrain: oceans deep->shallow blue for t<0.5, land green->brown->white for t>=0.5.
export const terrain = ramp([
  [0.0, [12, 36, 84]],
  [0.35, [28, 96, 168]],
  [0.49, [80, 160, 200]],
  [0.5, [70, 130, 70]],
  [0.65, [110, 160, 80]],
  [0.8, [150, 130, 80]],
  [0.92, [130, 100, 70]],
  [1.0, [240, 240, 240]],
]);

// Population / biomass density (black -> warm).
export const density = ramp([
  [0.0, [20, 18, 28]],
  [0.4, [120, 40, 70]],
  [0.7, [220, 110, 50]],
  [1.0, [255, 230, 150]],
]);

// Productivity (barren -> lush green).
export const growth = ramp([
  [0.0, [30, 30, 36]],
  [0.4, [40, 90, 50]],
  [0.75, [90, 175, 70]],
  [1.0, [200, 245, 150]],
]);

// Minerals (dark -> gold).
export const mineral = ramp([
  [0.0, [24, 22, 28]],
  [0.5, [120, 90, 30]],
  [1.0, [240, 200, 90]],
]);

// Influence / territory heat (cool -> magenta).
export const influence = ramp([
  [0.0, [22, 24, 36]],
  [0.5, [90, 60, 160]],
  [1.0, [240, 120, 220]],
]);

export function rgbCss([r, g, b]: RGB): string {
  return `rgb(${r},${g},${b})`;
}
