// The bootstrap hook: fetch the backend config once on load. Until it resolves the UI uses the
// safe fallback, so the app always renders; on success the real backend-owned values take over, and
// on failure the error is surfaced (the server is likely down) while the fallback keeps the UI usable.

import { useEffect, useState } from "react";
import { fetchConfig, FALLBACK_CONFIG, type ServerConfig } from "./client";

export type ConfigStatus = "loading" | "ready" | "error";

export interface ConfigState {
  config: ServerConfig;
  status: ConfigStatus;
  error?: string;
}

export function useConfig(): ConfigState {
  const [state, setState] = useState<ConfigState>({
    config: FALLBACK_CONFIG,
    status: "loading",
  });

  useEffect(() => {
    const ac = new AbortController();
    fetchConfig(ac.signal)
      .then((config) => setState({ config, status: "ready" }))
      .catch((e: unknown) => {
        if (ac.signal.aborted) return;
        setState({
          config: FALLBACK_CONFIG,
          status: "error",
          error: e instanceof Error ? e.message : String(e),
        });
      });
    return () => ac.abort();
  }, []);

  return state;
}
