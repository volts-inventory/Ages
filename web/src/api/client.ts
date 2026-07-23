// The API layer: the ONE place the frontend talks to the backend. Everything that crosses the
// network — the bootstrap config fetch and the live WebSocket feed — goes through here. The rest of
// the app (the store, the components) depends on this module's typed surface, never on `fetch` or
// `WebSocket` directly. Swapping transports (e.g. SSE, a mock) means changing only this file.

import type { Envelope, EventLine, FeedMessage, HeaderLine } from "../feed/types";

// The app's base path (Vite `base`, e.g. "/" standalone or "/ages/" when mounted under a sub-path
// behind a reverse proxy). Every backend path is resolved against it so the frontend works in both
// layouts without hardcoding a prefix. `import.meta.env.BASE_URL` always ends with a slash.
const BASE_URL = import.meta.env.BASE_URL;

/** Resolve a root-relative backend path (`/api/…`, `/ws`) against the app's base path. */
function withBase(path: string): string {
  return `${BASE_URL}${path.replace(/^\//, "")}`;
}

// ---- Bootstrap config (GET /api/config) -------------------------------------------------------

/** The backend-owned defaults/limits/capabilities the browser fetches on load. Mirrors
 *  `crates/server/src/config.rs::ServerConfig`. */
export interface ServerConfig {
  server_version: string;
  feed_schema_version: number;
  keyframe_cadence: number;
  ws_path: string;
  defaults: { seed: number; cells: number };
  limits: { min_cells: number; max_cells: number };
}

/** A safe fallback used only if `/api/config` cannot be reached, so the UI still renders. It mirrors
 *  the backend defaults; the real values replace it the moment the fetch succeeds. */
export const FALLBACK_CONFIG: ServerConfig = {
  server_version: "unknown",
  feed_schema_version: 11,
  keyframe_cadence: 64,
  ws_path: "/ws",
  defaults: { seed: 7, cells: 10242 },
  limits: { min_cells: 64, max_cells: 131072 },
};

/** Fetch the bootstrap config. Throws on a non-OK response or a network error. */
export async function fetchConfig(signal?: AbortSignal): Promise<ServerConfig> {
  const res = await fetch(withBase("/api/config"), { signal, headers: { accept: "application/json" } });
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
  /** The scanned census outcome if the seed-scan DB has it (a prior at the 64-cell census grid). */
  db_tier?: "dead" | "frozen" | "boiled" | "microbial" | "civ";
}

/** A good seed drawn from the seed-scan DB (roadmap #14) — a SELECTED census sample, not a guarantee. */
export interface GoodSeed {
  seed: number;
  tier: string;
  peak_n_civ: number;
}
export interface GoodResponse {
  seeds: GoodSeed[];
  tier: "civ" | "life";
  scanned: number;
}

/** Draw good seeds from the seed-scan DB. `tier`: "civ" (civilization worlds) or "life" (any life). */
export async function fetchGoodSeeds(
  tier: "civ" | "life",
  opts: { limit?: number; signal?: AbortSignal } = {},
): Promise<GoodResponse> {
  const q = new URLSearchParams({ tier });
  if (opts.limit != null) q.set("limit", String(opts.limit));
  const res = await fetch(withBase(`/api/good?${q}`), { signal: opts.signal, headers: { accept: "application/json" } });
  if (!res.ok) throw new Error(`/api/good returned ${res.status}`);
  return (await res.json()) as GoodResponse;
}

/** The seed-scan coverage (roadmap #14 settings/monitor). */
export interface Coverage {
  scanned: number;
  life: number;
  civ: number;
  scan_cells: number;
  scan_steps: number;
}
export async function fetchCoverage(signal?: AbortSignal): Promise<Coverage> {
  const res = await fetch(withBase("/api/coverage"), { signal, headers: { accept: "application/json" } });
  if (!res.ok) throw new Error(`/api/coverage returned ${res.status}`);
  return (await res.json()) as Coverage;
}

/** Probe a seed's closed-form viability. Instant (reads the engines' thresholds; runs no sim). */
export async function fetchViability(
  seed: number,
  opts: { cells?: number; signal?: AbortSignal } = {},
): Promise<Viability> {
  const q = new URLSearchParams({ seed: String(seed) });
  if (opts.cells != null) q.set("cells", String(opts.cells));
  const res = await fetch(withBase(`/api/viability?${q}`), {
    signal: opts.signal,
    headers: { accept: "application/json" },
  });
  if (!res.ok) throw new Error(`/api/viability returned ${res.status}`);
  return (await res.json()) as Viability;
}

// ---- The live feed (WebSocket /ws) ------------------------------------------------------------

/** The run-determining parameters a stream opens with (mirrors the `/ws` query). The census profile is
 *  fixed (the every-world-civ mode was removed), so it is no longer a parameter. */
export interface RunParams {
  seed: number;
  cells?: number;
  years?: number;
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
  // Resolve the (root-relative) ws path against the app's base path, so it lands under the same
  // prefix as the rest of the app when mounted behind a sub-path proxy.
  return `${proto}://${location.host}${withBase(wsPath)}?${q.toString()}`;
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
