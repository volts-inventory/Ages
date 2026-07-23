import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

// During `npm run dev`, proxy the WebSocket feed to a locally-running `ages serve` (default :8080)
// so the React dev server (HMR) and the Rust feed coexist. In production the built assets are served
// by `ages serve` itself, so /ws is same-origin and no proxy is involved.
const AGES_SERVE = process.env.AGES_SERVE_ORIGIN ?? "http://127.0.0.1:8080";

// Optional sub-path mount (e.g. AGES_BASE_PATH=/ages) so the built app can live behind a
// path-routing reverse proxy without subdomains. Unset ⇒ "/" (served at the root, unchanged).
// This MUST match the server's --base-path / AGES_BASE_PATH so assets and /api|/ws line up.
function normalizeBase(raw: string | undefined): string {
  const trimmed = (raw ?? "").trim().replace(/^\/+|\/+$/g, "");
  return trimmed ? `/${trimmed}/` : "/";
}
const base = normalizeBase(process.env.AGES_BASE_PATH);

export default defineConfig({
  base,
  plugins: [react()],
  // Emit into web/dist, which `ages serve` serves via ServeDir.
  build: { outDir: "dist", emptyOutDir: true },
  server: {
    proxy: {
      "/ws": { target: AGES_SERVE, ws: true, changeOrigin: true },
      "/api": { target: AGES_SERVE, changeOrigin: true },
    },
  },
});
