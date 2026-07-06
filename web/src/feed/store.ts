// The feed store: a React hook that owns run STATE and pacing, derived from the typed feed messages
// the API layer delivers. All transport (WebSocket lifecycle, URL building, JSON parsing) lives in
// `../api/client`; this module never touches `WebSocket` or `fetch` — it only reacts to parsed
// messages and asks the API layer to open/close/command a feed.

import { useCallback, useReducer, useRef } from "react";
import {
  openFeed,
  type ControlCommand,
  type FeedConnection,
  type RunParams,
  type ServerConfig,
} from "../api/client";
import type {
  CivRenderLine,
  EventLine,
  FeedMessage,
  Geometry,
  HeaderLine,
  KeyframeLine,
} from "./types";
import { narrateBeat, NO_SUBJECT_CIV, type BeatTier, type CivContext } from "./beatLabels";
import { capabilityName, listCapabilityBits } from "./capabilityNames";
import {
  civLineage,
  classifyRoad,
  lineage,
  worldLineage,
  type LineageId,
  type LineageSelection,
} from "./lineages";
import { nationName } from "../lib/worldpaint";

export type { RunParams } from "../api/client";

export type FeedStatus = "idle" | "connecting" | "streaming" | "ended" | "error";

export interface LogEntry {
  id: number;
  tick: number;
  kind: "beat" | "diagnostic" | "promotion" | "terminal";
  text: string;
  /** Significance of a narrative beat — drives emphasis/dimming in the Chronicle. */
  tier?: BeatTier;
  /** Consecutive entries sharing a mergeKey collapse into one counted line. */
  mergeKey?: string;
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
  /**
   * Which technology-lineage VOCABULARY names the emergent capability bits and eras — "auto"
   * (default) classifies each civ from the road it actually walked; a specific id forces one.
   * Pure presentation: the record bytes and kernel state never change (see lineages.ts).
   */
  lineage: LineageSelection;
}

const MAX_LOG = 250;

const initialState: FeedState = {
  status: "idle",
  paused: false,
  delayMs: 0,
  frames: 0,
  log: [],
  lineage: "auto",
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
  | { type: "lineage"; selection: LineageSelection };

let logSeq = 0;

function reducer(state: FeedState, action: Action): FeedState {
  switch (action.type) {
    case "connecting":
      // A new run resets everything EXCEPT the chosen lineage vocabulary (a viewer preference).
      return { ...initialState, status: "connecting", lineage: state.lineage };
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
      const last = state.log[state.log.length - 1];
      // Merge consecutive beats by mergeKey when present (so routine churn aggregates even as the
      // counted tick advances); otherwise fall back to exact-text identity for the other kinds.
      const sameAsLast =
        last &&
        last.kind === action.entry.kind &&
        (action.entry.mergeKey !== undefined
          ? last.mergeKey === action.entry.mergeKey
          : last.text === action.entry.text);
      if (sameAsLast) {
        const merged = {
          ...last,
          count: last.count + 1,
          tick: action.entry.tick,
          text: action.entry.text,
        };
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
    case "lineage":
      return { ...state, lineage: action.selection };
    default:
      return state;
  }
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
  setLineage: (selection: LineageSelection) => void;
}

export function useFeed(config: ServerConfig): FeedApi {
  const [state, dispatch] = useReducer(reducer, initialState);
  const connRef = useRef<FeedConnection | null>(null);
  // Track the latest macro-tick so between-keyframe beats are labelled with a sensible time.
  const tickRef = useRef(0);
  // Latest committed per-civ snapshot, so a civ-scoped beat can narrate concrete detail (its
  // realized tool count, complexity band, dominant collapse pressure) from real state.
  const civsRef = useRef<CivRenderLine[]>([]);
  // Per-civ set of capability bits we've ALREADY announced as a discovery, so each civ's first
  // realization of a given capability is narrated once (and only once — bits can flap as the kernel
  // re-derives them each step, but a discovery is a one-time story event).
  const seenTechRef = useRef<Map<number, Set<number>>>(new Map());
  // Per-civ last ANNOUNCED road (the classified lineage), so the chronicle tells the story of a
  // civ setting out on — or turning onto — a road exactly once per change.
  const roadRef = useRef<Map<number, LineageId>>(new Map());
  // Mirror of state.lineage so the message-fold path (a plain function, not a hook) can name
  // capabilities/eras under the chosen vocabulary at narration time.
  const lineageRef = useRef<LineageSelection>("auto");
  // Keep the latest ws path without rebuilding `connect` on every config change.
  const wsPathRef = useRef(config.ws_path);
  wsPathRef.current = config.ws_path;
  lineageRef.current = state.lineage;

  const send = useCallback((cmd: ControlCommand) => {
    connRef.current?.send(cmd);
  }, []);

  const disconnect = useCallback(() => {
    connRef.current?.close();
    connRef.current = null;
  }, []);

  const connect = useCallback(
    (params: RunParams) => {
      disconnect();
      tickRef.current = 0;
      civsRef.current = [];
      seenTechRef.current = new Map();
      roadRef.current = new Map();
      dispatch({ type: "connecting" });
      connRef.current = openFeed(wsPathRef.current, params, {
        onMessage: (msg) =>
          applyMessage(msg, dispatch, tickRef, civsRef, seenTechRef, roadRef, lineageRef),
        onError: (message) => dispatch({ type: "error", message }),
        onClose: () => dispatch({ type: "closed" }),
      });
    },
    [disconnect],
  );

  const pause = useCallback(() => {
    send({ cmd: "pause" });
    dispatch({ type: "paused", paused: true });
  }, [send]);

  const resume = useCallback(() => {
    send({ cmd: "resume" });
    dispatch({ type: "paused", paused: false });
  }, [send]);

  const step = useCallback(() => {
    send({ cmd: "step" });
  }, [send]);

  const setDelay = useCallback(
    (ms: number) => {
      send({ cmd: "speed", value: ms });
      dispatch({ type: "delay", delayMs: ms });
    },
    [send],
  );

  const setLineage = useCallback((selection: LineageSelection) => {
    dispatch({ type: "lineage", selection });
  }, []);

  return { state, connect, disconnect, pause, resume, step, setDelay, setLineage };
}

/** Fold one typed feed message into reducer actions. */
function applyMessage(
  msg: FeedMessage,
  dispatch: React.Dispatch<Action>,
  tickRef: React.MutableRefObject<number>,
  civsRef: React.MutableRefObject<CivRenderLine[]>,
  seenTechRef: React.MutableRefObject<Map<number, Set<number>>>,
  roadRef: React.MutableRefObject<Map<number, LineageId>>,
  lineageRef: React.MutableRefObject<LineageSelection>,
): void {
  if ("kind" in msg) {
    if (msg.kind === "geometry") {
      dispatch({
        type: "geometry",
        geometry: { n_cells: msg.n_cells, lat: msg.lat, lon: msg.lon },
      });
    } else if (msg.kind === "stream_end") {
      dispatch({ type: "closed" });
    }
    return;
  }
  if ("record" in msg) {
    dispatch({ type: "header", header: msg });
    return;
  }
  applyEvent(msg, dispatch, tickRef, civsRef, seenTechRef, roadRef, lineageRef);
}

/**
 * Narrate each civ SETTING OUT ON — or TURNING ONTO — its technological road, classified from its
 * committed capability bits (the same read as the Technology tab's badge and the Rust tellings'
 * civ chapters). Always the CLASSIFIED road, never the forced vocabulary: this line is a CLAIM
 * about the civ, not a naming choice — and it stays silent while no distinct road is readable
 * (no bits / undifferentiated lore), so the chronicle never invents a road.
 */
function announceRoads(
  civs: CivRenderLine[],
  tick: number,
  roadRef: React.MutableRefObject<Map<number, LineageId>>,
  dispatch: React.Dispatch<Action>,
): void {
  for (let i = 0; i < civs.length; i++) {
    const road = classifyRoad(listCapabilityBits(civs[i].capability));
    if (road === null) continue;
    const prev = roadRef.current.get(i);
    if (prev === road) continue;
    roadRef.current.set(i, road);
    const epithet = lineage(road).road;
    dispatch({
      type: "log",
      entry: {
        tick,
        kind: "beat",
        text:
          prev === undefined
            ? `${nationName(i)} sets out on ${epithet}.`
            : `${nationName(i)} turns onto ${epithet}.`,
        tier: "notable",
        mergeKey: `road:${i}:${road}`,
      },
    });
  }
}

/**
 * Narrate the NAMED capabilities each civ has realized for the first time this keyframe, by diffing
 * its committed capability bitset against the set we've already announced. The specific capability
 * (metallurgy, agriculture, combustion engines…) is decoded from the bit via capabilityNames.ts.
 * A civ that vaults several capabilities at once gets one summary line instead of a flood.
 */
function announceDiscoveries(
  civs: CivRenderLine[],
  tick: number,
  seenTechRef: React.MutableRefObject<Map<number, Set<number>>>,
  dispatch: React.Dispatch<Action>,
  selection: LineageSelection,
): void {
  for (let i = 0; i < civs.length; i++) {
    const bits = listCapabilityBits(civs[i].capability);
    if (bits.length === 0) continue;
    // Name this civ's discoveries in the vocabulary of the road IT walked (or the forced one).
    const lin = civLineage(selection, bits);
    let seen = seenTechRef.current.get(i);
    if (!seen) {
      seen = new Set();
      seenTechRef.current.set(i, seen);
    }
    const fresh = bits.filter((b) => !seen!.has(b));
    if (fresh.length === 0) continue;
    fresh.forEach((b) => seen!.add(b));
    const who = nationName(i);
    if (fresh.length <= 3) {
      for (const b of fresh) {
        dispatch({
          type: "log",
          entry: {
            tick,
            kind: "beat",
            text: `${who} masters ${capabilityName(b, lin)}.`,
            tier: "notable",
            mergeKey: `tech:${i}:${b}`,
          },
        });
      }
    } else {
      const lead = fresh.slice(0, 2).map((b) => capabilityName(b, lin)).join(", ");
      dispatch({
        type: "log",
        entry: {
          tick,
          kind: "beat",
          text: `${who} advances on many fronts — ${lead}, and ${fresh.length - 2} more.`,
          tier: "notable",
          mergeKey: `techburst:${i}:${tick}`,
        },
      });
    }
  }
}

/** Lift the subject civ's latest committed state into the concrete detail narration can use. */
function civContext(
  subjectCiv: number,
  civs: CivRenderLine[],
): CivContext | undefined {
  if (subjectCiv === NO_SUBJECT_CIV || subjectCiv < 0 || subjectCiv >= civs.length) return undefined;
  const c = civs[subjectCiv];
  return {
    toolCount: c.tool_count,
    complexity: c.state.complexity,
    dominantPressure: c.collapse.pressures[0],
  };
}

function applyEvent(
  ev: EventLine,
  dispatch: React.Dispatch<Action>,
  tickRef: React.MutableRefObject<number>,
  civsRef: React.MutableRefObject<CivRenderLine[]>,
  seenTechRef: React.MutableRefObject<Map<number, Set<number>>>,
  roadRef: React.MutableRefObject<Map<number, LineageId>>,
  lineageRef: React.MutableRefObject<LineageSelection>,
): void {
  switch (ev.type) {
    case "Keyframe":
      tickRef.current = ev.macro_tick;
      civsRef.current = ev.render_state.civs;
      // Narrate any newly-realized NAMED capabilities before committing the frame, then any
      // road a civ has set out on (or turned onto) as its knowledge subgraph took shape.
      announceDiscoveries(
        ev.render_state.civs,
        ev.macro_tick,
        seenTechRef,
        dispatch,
        lineageRef.current,
      );
      announceRoads(ev.render_state.civs, ev.macro_tick, roadRef, dispatch);
      dispatch({ type: "keyframe", keyframe: ev });
      break;
    case "Beat": {
      // Turn the raw beat into a narrative line: prose, named nations, ranked by significance, with
      // routine churn aggregated and civ-scoped beats enriched from the latest keyframe snapshot.
      // Pure-noise beats (per-tick stellar pacemaker) are dropped. World-scale era names follow the
      // leading civ's lineage (the civilization writing the age), or the forced selection.
      const n = narrateBeat(
        ev,
        civContext(ev.subject_civ, civsRef.current),
        worldLineage(lineageRef.current, civsRef.current),
      );
      if (n.drop) break;
      dispatch({
        type: "log",
        entry: { tick: ev.tick, kind: "beat", text: n.text, tier: n.tier, mergeKey: n.mergeKey },
      });
      break;
    }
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
        entry: { tick: tickRef.current, kind: "diagnostic", text: `Diagnostic ${ev.code}` },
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
