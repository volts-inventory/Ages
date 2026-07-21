// The world map: a clean political/cartographic view. Per-cell fields are rendered into a high-res
// field (crisp Voronoi fill with stroked coastlines + national borders + a coastal-shelf glow — see
// lib/worldpaint) and supersampled down to the display canvas, then nation labels are drawn over the
// top in a serif face. The analytical layers reuse the same crisp fill coloured by their colormap.
// Hovering a territory highlights that empire and opens a stats panel. Pure Canvas2D — no GPU.

import { useEffect, useRef, useState } from "react";
import { useMemo } from "react";
import { capabilityName, listCapabilityBits } from "../feed/capabilityNames";
import { civLineage } from "../feed/lineages";
import type { CivRenderLine, Geometry, PerCellMapRenderLine } from "../feed/types";
import type { Legend, MapLayer } from "../lib/mapLayer";
import { num, prettyTag } from "../lib/format";
import { civColor, FH, FW, type HitField, nationName, renderField, surfaceLegend } from "../lib/worldpaint";
import { MapLegend } from "./MapLegend";

export interface WorldMapProps {
  geometry: Geometry;
  layer: MapLayer;
  map: PerCellMapRenderLine;
  /** Surface view ⇒ coastlines, nation colours + borders + labels; otherwise the layer colormap. */
  terrain: boolean;
  /** The world's liquid-water budget (kernel quantity) — sets the ocean waterline. */
  hydrosphere: number;
  /** The world seed — drives the client-generated terrain (continents/coastlines). */
  seed: number;
  /** Civ records for the hover panel; owner index (from the map) selects the empire's stats. */
  civs?: CivRenderLine[];
}

const ASPECT = 0.5; // 2:1 equirectangular
const MAX_LABELS = 44;

/** Label a civ by its owner index: A, B, C… then the raw number past 26 (matches the Civ tab). */
function civLabel(i: number): string {
  return i < 26 ? String.fromCharCode(65 + i) : String(i);
}

/** Wrap a nation name to at most two balanced lines (like "Kingdom of / Tolosania") when it is long. */
function wrapLabel(name: string): string[] {
  const words = name.split(" ");
  if (words.length < 2 || name.length <= 11) return [name];
  // Find the split point that most evenly balances the two lines by character length.
  let best = 1;
  let bestDiff = Infinity;
  for (let i = 1; i < words.length; i++) {
    const a = words.slice(0, i).join(" ").length;
    const b = words.slice(i).join(" ").length;
    const diff = Math.abs(a - b);
    if (diff < bestDiff) {
      bestDiff = diff;
      best = i;
    }
  }
  return [words.slice(0, best).join(" "), words.slice(best).join(" ")];
}

/** Owner (civ index) at field pixel (fx,fy), or -1 for open sea / unclaimed land. */
function ownerAt(hit: HitField | null, fx: number, fy: number): number {
  if (!hit) return -1;
  const x = Math.max(0, Math.min(FW - 1, fx | 0));
  const y = Math.max(0, Math.min(FH - 1, fy | 0));
  const idx = y * FW + x;
  if (hit.oceanPx[idx]) return -1;
  const o = hit.owner[hit.cellW[idx]];
  return o >= 0 ? o : -1;
}

export function WorldMap({ geometry, layer, map, terrain, hydrosphere, seed, civs }: WorldMapProps) {
  const wrapRef = useRef<HTMLDivElement>(null);
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const highlightRef = useRef<HTMLCanvasElement>(null);
  const [width, setWidth] = useState(760);
  const [hoverOwner, setHoverOwner] = useState<number | null>(null);
  const [hoverPos, setHoverPos] = useState<{ x: number; y: number } | null>(null);

  useEffect(() => {
    const el = wrapRef.current;
    if (!el) return;
    const ro = new ResizeObserver((entries) => {
      const w = entries[0]?.contentRect.width;
      if (w) setWidth(Math.max(320, Math.floor(w)));
    });
    ro.observe(el);
    return () => ro.disconnect();
  }, []);

  const height = Math.round(width * ASPECT);
  const dpr = typeof window !== "undefined" ? window.devicePixelRatio || 1 : 1;

  // Rebuilt only when a keyframe (map), geometry, or the active layer changes.
  const result = useMemo(
    () => renderField(geometry, map, terrain, (i) => layer.colorAt(i), hydrosphere, seed),
    [geometry, map, layer, terrain, hydrosphere, seed],
  );

  // Base map + nation labels → the display canvas (supersampled from the high-res field).
  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const ctx = canvas.getContext("2d");
    if (!ctx) return;
    const W = Math.round(width * dpr);
    const H = Math.round(height * dpr);
    canvas.width = W;
    canvas.height = H;

    ctx.imageSmoothingEnabled = true;
    ctx.imageSmoothingQuality = "high";
    ctx.clearRect(0, 0, W, H);
    ctx.drawImage(result.canvas, 0, 0, W, H);

    // Nation labels (largest territories first): upright sepia serif with a soft CREAM halo (the
    // antique-plate label treatment), wrapped to two balanced lines for long multi-word names.
    const labels = [...result.labels].sort((a, b) => b.size - a.size).slice(0, MAX_LABELS);
    ctx.textAlign = "center";
    ctx.textBaseline = "middle";
    ctx.lineJoin = "round";
    const scale = W / FW;
    for (const l of labels) {
      const px = (l.x / FW) * W;
      const py = (l.y / FH) * H;
      const fs = Math.max(10 * dpr, Math.min(30 * dpr, (10 + Math.sqrt(l.size) * 2.2) * scale));
      ctx.font = `600 ${fs}px Georgia, "Iowan Old Style", "Times New Roman", serif`;
      ctx.lineWidth = Math.max(2.5, fs * 0.26);
      const lines = wrapLabel(l.name);
      const lh = fs * 1.02;
      const y0 = py - ((lines.length - 1) * lh) / 2;
      for (let i = 0; i < lines.length; i++) {
        const ly = y0 + i * lh;
        ctx.strokeStyle = "rgba(244,238,220,0.78)"; // cream halo for legibility over any fill
        ctx.strokeText(lines[i], px, ly);
        ctx.fillStyle = "rgba(59,47,42,0.94)"; // dark sepia-brown ink
        ctx.fillText(lines[i], px, ly);
      }
    }
  }, [result, width, height, dpr]);

  // Hover highlight: the hovered empire's territory gets a soft glow and a bright outline, drawn on a
  // SEPARATE overlay canvas so the (expensive) base map is never re-rendered on mouse-move. Rebuilt only
  // when the hovered empire changes, by scanning the field once for its owned pixels.
  useEffect(() => {
    const hc = highlightRef.current;
    if (!hc) return;
    const W = Math.round(width * dpr);
    const H = Math.round(height * dpr);
    hc.width = W;
    hc.height = H;
    const ctx = hc.getContext("2d");
    if (!ctx) return;
    ctx.clearRect(0, 0, W, H);
    const hit = result.hit;
    if (hoverOwner == null || !hit) return;
    const { cellW, owner, oceanPx } = hit;
    const off = document.createElement("canvas");
    off.width = FW;
    off.height = FH;
    const octx = off.getContext("2d");
    if (!octx) return;
    const oimg = octx.createImageData(FW, FH);
    const ob = oimg.data;
    const diff = (nidx: number): boolean => oceanPx[nidx] === 1 || owner[cellW[nidx]] !== hoverOwner;
    for (let y = 0; y < FH; y++) {
      for (let x = 0; x < FW; x++) {
        const idx = y * FW + x;
        if (oceanPx[idx] || owner[cellW[idx]] !== hoverOwner) continue;
        const base = y * FW;
        const rIdx = base + (x + 1 === FW ? 0 : x + 1);
        const lIdx = base + (x === 0 ? FW - 1 : x - 1);
        const uIdx = y > 0 ? idx - FW : idx;
        const dIdx = y < FH - 1 ? idx + FW : idx;
        const edge = diff(rIdx) || diff(lIdx) || diff(uIdx) || diff(dIdx);
        const o = idx * 4;
        if (edge) {
          ob[o] = 255;
          ob[o + 1] = 236;
          ob[o + 2] = 158;
          ob[o + 3] = 240; // bright gold frontier outline
        } else {
          ob[o] = 255;
          ob[o + 1] = 247;
          ob[o + 2] = 206;
          ob[o + 3] = 64; // soft warm glow over the territory
        }
      }
    }
    octx.putImageData(oimg, 0, 0);
    ctx.imageSmoothingEnabled = true;
    ctx.imageSmoothingQuality = "high";
    ctx.drawImage(off, 0, 0, W, H);
  }, [hoverOwner, result, width, height, dpr]);

  // Identify the empire under the pointer and open/move/close the panel. Unified across input types:
  // a mouse HOVER tracks continuously; a touch TAP inspects the tapped empire (and a tap on sea/unclaimed
  // land dismisses it). Works on iPhone where there is no hover — the panel is driven by taps, not moves.
  const pick = (clientX: number, clientY: number, el: HTMLCanvasElement) => {
    if (!terrain || !result.hit) return;
    const rect = el.getBoundingClientRect();
    const cx = clientX - rect.left;
    const cy = clientY - rect.top;
    const o = ownerAt(result.hit, (cx / rect.width) * FW, (cy / rect.height) * FH);
    if (o < 0) {
      if (hoverOwner !== null) setHoverOwner(null);
      setHoverPos(null);
      return;
    }
    if (o !== hoverOwner) setHoverOwner(o);
    setHoverPos({ x: cx, y: cy });
  };
  // Mouse hover: track on move. Touch: skip move (so a scroll doesn't drag the panel) — taps handle it.
  const onPointerMove = (e: React.PointerEvent<HTMLCanvasElement>) => {
    if (e.pointerType === "touch") return;
    pick(e.clientX, e.clientY, e.currentTarget);
  };
  // A press/tap inspects the empire (the primary interaction on touch; harmless as a click on desktop).
  const onPointerDown = (e: React.PointerEvent<HTMLCanvasElement>) => {
    pick(e.clientX, e.clientY, e.currentTarget);
  };
  // Only the mouse "leaves"; a lifted finger keeps the panel up so it stays readable until the next tap.
  const onPointerLeave = (e: React.PointerEvent<HTMLCanvasElement>) => {
    if (e.pointerType === "touch") return;
    setHoverOwner(null);
    setHoverPos(null);
  };

  // Surface view: describe the legend from what was actually painted, not a fixed Ocean/Land/Ice template.
  const shownLayer: MapLayer =
    terrain
      ? { ...layer, legend: { kind: "swatches", items: surfaceLegend(result.facts, result.solvent) } as Legend }
      : layer;

  // The honest surface note: name the solvent when there's a hydrosphere, or flag undifferentiated crust.
  const surfaceNote = !terrain
    ? null
    : hydrosphere > 0
      ? result.solvent
        ? result.solvent.name
        : "No liquid solvent (frozen/boiled)"
      : !result.facts.differentiated
        ? "Undifferentiated crust — no basins carved"
        : null;

  return (
    <div className="map-wrap" ref={wrapRef}>
      <div className="map-frame">
        <canvas
          ref={canvasRef}
          style={{ width, height }}
          className="map-canvas"
          onPointerMove={onPointerMove}
          onPointerDown={onPointerDown}
          onPointerLeave={onPointerLeave}
        />
        <canvas
          ref={highlightRef}
          style={{ width, height }}
          className="map-highlight"
          aria-hidden="true"
        />
        {/* A soft cartographic vignette + inner bevel, painted over the canvas for framed depth. */}
        <div className="map-vignette" aria-hidden="true" />
        {surfaceNote && (
          <div className="solvent-tag" title="Surface state at this world's temperature and water budget">
            {surfaceNote}
          </div>
        )}
      </div>
      {/* The panel lives OUTSIDE the (overflow-hidden) frame so it can extend past the map edge —
          important on a short phone-height map where it would otherwise be clipped. */}
      {hoverOwner != null && hoverPos && (
        <NationPanel
          owner={hoverOwner}
          civ={civs?.[hoverOwner]}
          x={hoverPos.x}
          y={hoverPos.y}
          frameW={width}
          frameH={height}
        />
      )}
      <MapLegend layer={shownLayer} />
    </div>
  );
}

/** The floating stats card shown while hovering an empire's territory. */
function NationPanel({
  owner,
  civ,
  x,
  y,
  frameW,
  frameH,
}: {
  owner: number;
  civ?: CivRenderLine;
  x: number;
  y: number;
  frameW: number;
  frameH: number;
}) {
  const [r, g, b] = civColor(owner);
  // On a narrow phone map the map itself is short, so use a tighter, smaller panel with fewer tool tags.
  const compact = frameW < 480;
  const PW = compact ? Math.min(frameW - 12, 250) : Math.min(234, Math.max(168, frameW - 16));
  // Which tools this empire actually holds: decode its capability bitset into named capabilities in the
  // civ's own lineage vocabulary (the same naming the Technology tab uses), so the panel shows WHAT it
  // knows, not just how many — the first few, with a "+N more" overflow.
  const bits = civ?.capability ? listCapabilityBits(civ.capability) : [];
  const lin = civLineage("auto", bits);
  const MAX_TOOLS = compact ? 2 : 4;
  // Flip the panel to the cursor's left near the right edge; clamp vertically inside the frame.
  const left = x > frameW - PW - 20 ? Math.max(8, x - PW - 16) : x + 18;
  const top = Math.min(Math.max(8, y + 16), Math.max(8, frameH - (compact ? 150 : 210)));
  return (
    <div className={`nation-panel${compact ? " compact" : ""}`} style={{ left, top, width: PW }}>
      <div className="np-head">
        <span className="np-swatch" style={{ background: `rgb(${r},${g},${b})` }} />
        <div className="np-titles">
          <div className="np-name">{nationName(owner)}</div>
          <div className="np-sub">
            Civ {civLabel(owner)}
            {civ ? ` · ${prettyTag(civ.state.phase)}` : ""}
          </div>
        </div>
      </div>
      {!civ ? (
        <div className="np-empty">No civ record for this territory.</div>
      ) : compact ? (
        // Phone: a single tight row of the key numbers; capabilities live in the Technology tab.
        <div className="np-stats np-stats-3">
          <div>
            <b>{num(civ.population)}</b>
            <span>Pop</span>
          </div>
          <div>
            <b>{civ.claimed_cell_count.toLocaleString()}</b>
            <span>Territory</span>
          </div>
          <div>
            <b>{civ.tool_count}</b>
            <span>Tools</span>
          </div>
        </div>
      ) : (
        <div className="np-stats">
          <div>
            <b>{num(civ.population)}</b>
            <span>Population</span>
          </div>
          <div>
            <b>{civ.claimed_cell_count.toLocaleString()}</b>
            <span>Territory</span>
          </div>
          <div>
            <b>{civ.tool_count}</b>
            <span>Tools</span>
          </div>
          <div>
            <b>{prettyTag(civ.state.complexity)}</b>
            <span>Complexity</span>
          </div>
        </div>
      )}
      {!compact && bits.length > 0 && (
        <div className="np-tools">
          <div className="np-tools-label">Capabilities</div>
          <div className="np-tool-tags">
            {bits.slice(0, MAX_TOOLS).map((bit) => (
              <span key={bit} className="np-tool">
                {capabilityName(bit, lin)}
              </span>
            ))}
            {bits.length > MAX_TOOLS && (
              <span className="np-tool np-tool-more">+{bits.length - MAX_TOOLS} more</span>
            )}
          </div>
        </div>
      )}
    </div>
  );
}
