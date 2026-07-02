// The Ages dashboard shell: controls, the seven-tab bar, the active tab, and the live chronicle.

import { useState } from "react";
import { useConfig } from "./api/useConfig";
import { Chronicle } from "./components/Chronicle";
import { Controls } from "./components/Controls";
import { RunDialog } from "./components/RunDialog";
import { TabBar, type TabDef } from "./components/TabBar";
import { useFeed } from "./feed/store";
import type { TabProps } from "./tabs/types";
import { WorldTab } from "./tabs/WorldTab";
import { CivTab } from "./tabs/CivTab";
import { PlanetTab } from "./tabs/PlanetTab";
import { ScienceTab } from "./tabs/ScienceTab";
import { TechnologyTab } from "./tabs/TechnologyTab";
import { CultureTab } from "./tabs/CultureTab";
import { LifeTab } from "./tabs/LifeTab";

const TABS: Array<TabDef & { Component: (p: TabProps) => JSX.Element }> = [
  { id: "world", label: "World", Component: WorldTab },
  { id: "civ", label: "Civ", Component: CivTab },
  { id: "planet", label: "Planet", Component: PlanetTab },
  { id: "science", label: "Science", Component: ScienceTab },
  { id: "tech", label: "Technology", Component: TechnologyTab },
  { id: "culture", label: "Culture", Component: CultureTab },
  { id: "life", label: "Life", Component: LifeTab },
];

export function App() {
  const { config, status: configStatus, error: configError } = useConfig();
  const feed = useFeed(config);
  const [active, setActive] = useState("world");
  // The seed/profile dialog opens on load and whenever the user asks for a new world.
  const [dialogOpen, setDialogOpen] = useState(true);
  const { state } = feed;

  const Active = TABS.find((t) => t.id === active)?.Component ?? WorldTab;
  const rs = state.keyframe?.render_state;
  const live = state.status === "connecting" || state.status === "streaming";

  return (
    <div className="app">
      {configStatus === "error" && (
        <div className="banner banner-error">
          Couldn't reach the server config ({configError}). Using defaults — is{" "}
          <code>ages serve</code> running?
        </div>
      )}
      <RunDialog
        open={dialogOpen}
        config={config}
        live={live}
        onStart={(p) => {
          feed.connect(p);
          setDialogOpen(false);
        }}
        onClose={() => setDialogOpen(false)}
      />
      <Controls feed={feed} onNewWorld={() => setDialogOpen(true)} />
      <TabBar tabs={TABS} active={active} onSelect={setActive} />
      <main className="stage">
        <div className="stage-main">
          {rs ? (
            <Active
              rs={rs}
              header={state.header}
              geometry={state.geometry}
              lineage={state.lineage}
            />
          ) : (
            <Welcome status={state.status} error={state.error} />
          )}
        </div>
        <Chronicle log={state.log} terminal={state.terminal} />
      </main>
    </div>
  );
}

function Welcome({ status, error }: { status: string; error?: string }) {
  return (
    <div className="welcome">
      <h1>Give it a number. Get a world.</h1>
      <p>
        Enter a seed and grow the entire deep-time history of a single planet — accretion, climate
        and oceans, the origin and evolution of life, the rise of minds and civilizations — and watch
        it unfold live. Same seed, same world, every time.
      </p>
      {status === "connecting" && <p className="welcome-status">Connecting to the kernel…</p>}
      {status === "error" && (
        <p className="welcome-status welcome-error">
          {error ?? "Could not connect."} Is <code>ages serve</code> running?
        </p>
      )}
      {status === "ended" && <p className="welcome-status">Run ended. Grow another world above.</p>}
    </div>
  );
}
