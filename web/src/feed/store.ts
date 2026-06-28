// The feed store: a React hook that owns the WebSocket lifecycle, parses the live feed into state,
// and exposes pacing controls. The UI renders the latest keyframe (a full world snapshot) plus a
// rolling chronicle of beats/diagnostics between keyframes.

import { useCallback, useReducer, useRef } from "react";
import type {
  EventLine,
  Geometry,
  HeaderLine,
  KeyframeLine,
} from "./types";

export type FeedStatus =
  | "idle"
  | "connecting"
  | "streaming"
  | "ended"
  | "error";

export interface RunParams {
  seed: number;
  cells?: number;
  years?: number;
  realistic: boolean;
}

export interface LogEntry {
  id: number;
  tick: number;
  kind: "beat" | "diagnostic" | "promotion" | "terminal";
  text: string;
  /** Consecutive identical entries are collapsed and counted, so the chronicle stays readable. */
  count: number;
}

export interface FeedState {
  status: FeedStatus;
  paused: boolean;
  /** Per-keyframe delay the server inserts during play, ms (the speed slider). */
  delayMs: number;
  header?: HeaderLine;
  geometry?: Geometry;
  keyframe?: KeyframeLine;
  /** Count of keyframes received this run. */
  frames: number;
  log: LogEntry[];
  terminal?: string;
  error?: string;
}

const MAX_LOG = 250;

const initialState: FeedState = {
  status: "idle",
  paused: false,
  delayMs: 0,
  frames: 0,
  log: [],
};

type Action =
  | { type: "connecting" }
  | { type: "header"; header: HeaderLine }
  | { type: "geometry"; geometry: Geometry }
  | { type: "keyframe"; keyframe: KeyframeLine }
  | { type: "log"; entry: Omit<LogEntry, "id" | "count"> }
  | { type: "terminal"; text: string }
  | { type: "closed" }
  | { type: "error"; message: string }
  | { type: "paused"; paused: boolean }
  | { type: "delay"; delayMs: number }
  | { type: "reset" };

let logSeq = 0;

function reducer(state: FeedState, action: Action): FeedState {
  switch (action.type) {
    case "reset":
      return { ...initialState };
    case "connecting":
      return { ...initialState, status: "connecting" };
    case "header":
      return { ...state, header: action.header };
    case "geometry":
      return { ...state, geometry: action.geometry };
    case "keyframe":
      return {
        ...state,
        status: "streaming",
        keyframe: action.keyframe,
        frames: state.frames + 1,
      };
    case "log": {
      // Collapse a run of identical consecutive beats into a single counted row.
      const last = state.log[state.log.length - 1];
      if (last && last.text === action.entry.text && last.kind === action.entry.kind) {
        const merged = { ...last, count: last.count + 1, tick: action.entry.tick };
        return { ...state, log: [...state.log.slice(0, -1), merged] };
      }
      const entry = { ...action.entry, id: logSeq++, count: 1 };
      const log = [...state.log, entry];
      if (log.length > MAX_LOG) log.splice(0, log.length - MAX_LOG);
      return { ...state, log };
    }
    case "terminal":
      return { ...state, status: "ended", terminal: action.text };
    case "closed":
      return { ...state, status: state.status === "error" ? "error" : "ended" };
    case "error":
      return { ...state, status: "error", error: action.message };
    case "paused":
      return { ...state, paused: action.paused };
    case "delay":
      return { ...state, delayMs: action.delayMs };
    default:
      return state;
  }
}

function buildWsUrl(params: RunParams): string {
  const proto = location.protocol === "https:" ? "wss" : "ws";
  const q = new URLSearchParams();
  q.set("seed", String(Math.max(0, Math.floor(params.seed) || 0)));
  if (params.cells != null) q.set("cells", String(params.cells));
  if (params.years != null) q.set("years", String(params.years));
  if (params.realistic) q.set("realistic", "true");
  return `${proto}://${location.host}/ws?${q.toString()}`;
}

/** Human-readable label for a terminal abort cause. */
function abortText(cause: string): string {
  switch (cause) {
    case "conservation_residual":
      return "Run aborted — conservation residual (a mass-closure check failed).";
    case "admissibility_exhaustion":
      return "Run aborted — admissibility exhausted.";
    case "panic_unwind":
      return "Run aborted — internal fault (panic caught at the edge).";
    default:
      return `Run aborted — ${cause}.`;
  }
}

export interface FeedApi {
  state: FeedState;
  connect: (params: RunParams) => void;
  disconnect: () => void;
  pause: () => void;
  resume: () => void;
  step: () => void;
  setDelay: (ms: number) => void;
}

export function useFeed(): FeedApi {
  const [state, dispatch] = useReducer(reducer, initialState);
  const wsRef = useRef<WebSocket | null>(null);
  // Track the latest macro-tick so between-keyframe beats are labelled with a sensible time.
  const tickRef = useRef(0);

  const send = useCallback((cmd: string, value?: number) => {
    const ws = wsRef.current;
    if (ws && ws.readyState === WebSocket.OPEN) {
      ws.send(JSON.stringify(value != null ? { cmd, value } : { cmd }));
    }
  }, []);

  const disconnect = useCallback(() => {
    const ws = wsRef.current;
    wsRef.current = null;
    if (ws) {
      ws.onmessage = null;
      ws.onclose = null;
      ws.onerror = null;
      try {
        ws.close();
      } catch {
        /* ignore */
      }
    }
  }, []);

  const connect = useCallback(
    (params: RunParams) => {
      disconnect();
      tickRef.current = 0;
      dispatch({ type: "connecting" });
      let ws: WebSocket;
      try {
        ws = new WebSocket(buildWsUrl(params));
      } catch (e) {
        dispatch({ type: "error", message: String(e) });
        return;
      }
      wsRef.current = ws;

      ws.onmessage = (ev) => {
        let msg: unknown;
        try {
          msg = JSON.parse(ev.data as string);
        } catch {
          return;
        }
        handleMessage(msg as Record<string, unknown>, dispatch, tickRef);
      };
      ws.onerror = () => {
        dispatch({ type: "error", message: "WebSocket error — is `ages serve` running?" });
      };
      ws.onclose = () => {
        dispatch({ type: "closed" });
      };
    },
    [disconnect],
  );

  const pause = useCallback(() => {
    send("pause");
    dispatch({ type: "paused", paused: true });
  }, [send]);

  const resume = useCallback(() => {
    send("resume");
    dispatch({ type: "paused", paused: false });
  }, [send]);

  const step = useCallback(() => {
    send("step");
  }, [send]);

  const setDelay = useCallback(
    (ms: number) => {
      send("speed", ms);
      dispatch({ type: "delay", delayMs: ms });
    },
    [send],
  );

  return { state, connect, disconnect, pause, resume, step, setDelay };
}

function handleMessage(
  msg: Record<string, unknown>,
  dispatch: React.Dispatch<Action>,
  tickRef: React.MutableRefObject<number>,
): void {
  // Server envelopes carry `kind`; the feed's own lines carry `record` (header) or `type` (event).
  if (typeof msg.kind === "string") {
    if (msg.kind === "geometry") {
      dispatch({
        type: "geometry",
        geometry: {
          n_cells: msg.n_cells as number,
          lat: msg.lat as number[],
          lon: msg.lon as number[],
        },
      });
    } else if (msg.kind === "stream_end") {
      dispatch({ type: "closed" });
    }
    return;
  }
  if (msg.record === "header") {
    dispatch({ type: "header", header: msg as unknown as HeaderLine });
    return;
  }
  if (typeof msg.type === "string") {
    handleEvent(msg as unknown as EventLine, dispatch, tickRef);
  }
}

function handleEvent(
  ev: EventLine,
  dispatch: React.Dispatch<Action>,
  tickRef: React.MutableRefObject<number>,
): void {
  switch (ev.type) {
    case "Keyframe": {
      tickRef.current = ev.macro_tick;
      dispatch({ type: "keyframe", keyframe: ev });
      break;
    }
    case "Beat":
      dispatch({
        type: "log",
        entry: {
          tick: tickRef.current,
          kind: "beat",
          text: `Beat #${ev.archetype_label}`,
        },
      });
      break;
    case "PromotionDeferred":
      dispatch({
        type: "log",
        entry: {
          tick: tickRef.current,
          kind: "promotion",
          text: `Civ ${ev.civ}: promotion deferred`,
        },
      });
      break;
    case "Diagnostic":
      dispatch({
        type: "log",
        entry: {
          tick: tickRef.current,
          kind: "diagnostic",
          text: `Diagnostic ${ev.code}`,
        },
      });
      break;
    case "RunEnd":
      dispatch({ type: "terminal", text: "Run complete." });
      dispatch({
        type: "log",
        entry: { tick: tickRef.current, kind: "terminal", text: "Run complete." },
      });
      break;
    case "RunAborted":
      dispatch({ type: "terminal", text: abortText(ev.cause) });
      dispatch({
        type: "log",
        entry: { tick: tickRef.current, kind: "terminal", text: abortText(ev.cause) },
      });
      break;
  }
}
