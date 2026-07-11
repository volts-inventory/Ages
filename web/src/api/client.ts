// The API layer: the ONE place the frontend talks to the backend. Everything that crosses the
// network — the bootstrap config fetch and the live WebSocket feed — goes through here. The rest of
// the app (the store, the components) depends on this module's typed surface, never on `fetch` or
// `WebSocket` directly. Swapping transports (e.g. SSE, a mock) means changing only this file.

import type { Envelope, EventLine, FeedMessage, HeaderLine } from "../feed/types";

// ---- Bootstrap config (GET /api/config) -------------------------------------------------------

/** The backend-owned defaults/limits/capabilities the browser fetches on load. Mirrors
 *  `crates/server/src/config.rs::ServerConfig`. */
export interface ServerConfig {
  server_version: string;
  feed_schema_version: number;
  keyframe_cadence: number;
  ws_path: string;
  defaults: { seed: number; cells: number; realistic: boolean };
  limits: { min_cells: number; max_cells: number };
  profiles: Array<{ id: string; label: string; realistic: boolean }>;
}

/** A safe fallback used only if `/api/config` cannot be reached, so the UI still renders. It mirrors
 *  the backend defaults; the real values replace it the moment the fetch succeeds. */
export const FALLBACK_CONFIG: ServerConfig = {
  server_version: "unknown",
  feed_schema_version: 9,
  keyframe_cadence: 64,
  ws_path: "/ws",
  defaults: { seed: 7, cells: 10242, realistic: false },
  limits: { min_cells: 32, max_cells: 131072 },
  profiles: [
    { id: "civ_rich", label: "Every-world-civ", realistic: false },
    { id: "default", label: "Realistic (rare emergence)", realistic: true },
  ],
};

/** Fetch the bootstrap config. Throws on a non-OK response or a network error. */
export async function fetchConfig(signal?: AbortSignal): Promise<ServerConfig> {
  const res = await fetch("/api/config", { signal, headers: { accept: "application/json" } });
  if (!res.ok) throw new Error(`/api/config returned ${res.status}`);
  return (await res.json()) as ServerConfig;
}

// ---- Closed-form seed viability (GET /api/viability) -------------------------------------------

/** The instant, physics-honest verdict for a `(seed, cells, profile)` — no simulation (roadmap #14).
 *  `viable` is a NECESSARY-condition verdict (not provably doomed), never a promise of life/civ. */
export interface Viability {
  world_lum: number;
  viable: boolean;
  verdict?: "climate_dead" | "grid_too_small";
  reason?: string;
  cells: number;
}

/** Probe a seed's closed-form viability. Instant (reads the engines' thresholds; runs no sim). */
export async function fetchViability(
  seed: number,
  opts: { cells?: number; realistic?: boolean; signal?: AbortSignal } = {},
): Promise<Viability> {
  const q = new URLSearchParams({ seed: String(seed) });
  if (opts.cells != null) q.set("cells", String(opts.cells));
  if (opts.realistic) q.set("realistic", "true");
  const res = await fetch(`/api/viability?${q}`, {
    signal: opts.signal,
    headers: { accept: "application/json" },
  });
  if (!res.ok) throw new Error(`/api/viability returned ${res.status}`);
  return (await res.json()) as Viability;
}

// ---- The live feed (WebSocket /ws) ------------------------------------------------------------

/** The run-determining parameters a stream opens with (mirrors the `/ws` query). */
export interface RunParams {
  seed: number;
  cells?: number;
  years?: number;
  realistic: boolean;
}

/** A pacing command sent up the socket. */
export type ControlCommand =
  | { cmd: "pause" }
  | { cmd: "resume" }
  | { cmd: "step" }
  | { cmd: "speed"; value: number };

export interface FeedHandlers {
  onMessage: (msg: FeedMessage) => void;
  onOpen?: () => void;
  onError?: (message: string) => void;
  onClose?: () => void;
}

/** A handle to an open feed: send pacing commands, or close it. */
export interface FeedConnection {
  send: (cmd: ControlCommand) => void;
  close: () => void;
}

/** Build the absolute WebSocket URL for a run from the (config-provided) path + same-origin host. */
function buildWsUrl(wsPath: string, params: RunParams): string {
  const proto = location.protocol === "https:" ? "wss" : "ws";
  const q = new URLSearchParams();
  q.set("seed", String(Math.max(0, Math.floor(params.seed) || 0)));
  if (params.cells != null) q.set("cells", String(params.cells));
  if (params.years != null) q.set("years", String(params.years));
  if (params.realistic) q.set("realistic", "true");
  return `${proto}://${location.host}${wsPath}?${q.toString()}`;
}

/** Parse one raw socket frame into a typed feed message, or null if it isn't one we recognize.
 *  The server's own envelopes carry `kind`; the feed's lines carry `record` (header) or `type`. */
export function parseFeedMessage(data: unknown): FeedMessage | null {
  if (typeof data !== "string") return null;
  let raw: unknown;
  try {
    raw = JSON.parse(data);
  } catch {
    return null;
  }
  if (typeof raw !== "object" || raw === null) return null;
  const obj = raw as Record<string, unknown>;
  if (typeof obj.kind === "string") return obj as unknown as Envelope;
  if (obj.record === "header") return obj as unknown as HeaderLine;
  if (typeof obj.type === "string") return obj as unknown as EventLine;
  return null;
}

/** Open a live feed for `params`. Returns a connection handle; invokes `handlers` as frames arrive. */
export function openFeed(
  wsPath: string,
  params: RunParams,
  handlers: FeedHandlers,
): FeedConnection {
  let ws: WebSocket;
  try {
    ws = new WebSocket(buildWsUrl(wsPath, params));
  } catch (e) {
    handlers.onError?.(String(e));
    return { send: () => {}, close: () => {} };
  }

  ws.onopen = () => handlers.onOpen?.();
  ws.onerror = () => handlers.onError?.("WebSocket error — is `ages serve` running?");
  ws.onclose = () => handlers.onClose?.();
  ws.onmessage = (ev) => {
    const msg = parseFeedMessage(ev.data);
    if (msg) handlers.onMessage(msg);
  };

  return {
    send: (cmd) => {
      if (ws.readyState === WebSocket.OPEN) ws.send(JSON.stringify(cmd));
    },
    close: () => {
      ws.onmessage = null;
      ws.onclose = null;
      ws.onerror = null;
      try {
        ws.close();
      } catch {
        /* ignore */
      }
    },
  };
}
