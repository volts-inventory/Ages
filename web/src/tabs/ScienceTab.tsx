// The Science tab: the knowledge-graph state across every (cell, civ) — hypothesis lifecycle,
// dependency structure, and the slow drift of distortion. A pure view over rs.knowledge.

import { Bar, Card, Empty, Stat, StatGrid } from "../components/ui";
import type { KnowledgeSummaryRenderLine } from "../feed/types";
import { int } from "../lib/format";
import type { TabProps } from "./types";

interface Aggregate {
  confirmed: number;
  proposed: number;
  overturned: number;
  derivedNodes: number;
  maxDepth: number;
  dependsEdges: number;
  refinesEdges: number;
  contradictsEdges: number;
  derivedChannels: number;
  mythologized: number;
  corrupted: number;
  unease: number;
}

function aggregate(lines: KnowledgeSummaryRenderLine[]): Aggregate {
  const a: Aggregate = {
    confirmed: 0,
    proposed: 0,
    overturned: 0,
    derivedNodes: 0,
    maxDepth: 0,
    dependsEdges: 0,
    refinesEdges: 0,
    contradictsEdges: 0,
    derivedChannels: 0,
    mythologized: 0,
    corrupted: 0,
    unease: 0,
  };
  for (const k of lines) {
    a.confirmed += k.confirmed;
    a.proposed += k.proposed;
    a.overturned += k.overturned;
    a.derivedNodes += k.derived_node_count;
    a.maxDepth = Math.max(a.maxDepth, k.max_depth);
    a.dependsEdges += k.depends_on_edges;
    a.refinesEdges += k.refines_edges;
    a.contradictsEdges += k.contradicts_edges;
    a.derivedChannels += k.derived_channels;
    a.mythologized += k.mythologized;
    a.corrupted += k.corrupted;
    a.unease += k.unease;
  }
  return a;
}

export function ScienceTab({ rs }: TabProps) {
  const lines = rs.knowledge;

  if (lines.length === 0) {
    return (
      <div className="tab-grid">
        <Card title="Science">
          <Empty>No knowledge has been established yet.</Empty>
        </Card>
      </div>
    );
  }

  const a = aggregate(lines);
  const lifecycleTotal = a.confirmed + a.proposed + a.overturned;
  const distortionMax = Math.max(1, a.mythologized, a.corrupted, a.unease);

  const active = lines
    .map((k, index) => ({ k, index }))
    .filter(({ k }) => k.confirmed + k.proposed + k.overturned > 0)
    .sort((x, y) => y.k.confirmed - x.k.confirmed)
    .slice(0, 20);

  return (
    <div className="tab-grid">
      <Card title="Aggregate" subtitle={`${int(lines.length)} knowledge summaries`}>
        <StatGrid>
          <Stat label="Confirmed" value={int(a.confirmed)} />
          <Stat label="Proposed" value={int(a.proposed)} />
          <Stat label="Overturned" value={int(a.overturned)} />
          <Stat label="Derived nodes" value={int(a.derivedNodes)} />
          <Stat label="Max depth" value={int(a.maxDepth)} hint="Deepest dependency chain" />
          <Stat label="Dependency edges" value={int(a.dependsEdges)} />
          <Stat label="Refines edges" value={int(a.refinesEdges)} />
          <Stat label="Contradicts edges" value={int(a.contradictsEdges)} />
          <Stat label="Derived channels" value={int(a.derivedChannels)} />
        </StatGrid>
      </Card>

      <Card title="Hypothesis lifecycle" subtitle="Confirmed vs proposed vs overturned">
        {lifecycleTotal > 0 ? (
          <>
            <Bar
              label="Confirmed"
              value={a.confirmed}
              max={lifecycleTotal}
              tone="good"
              caption={int(a.confirmed)}
            />
            <Bar
              label="Proposed"
              value={a.proposed}
              max={lifecycleTotal}
              tone="accent"
              caption={int(a.proposed)}
            />
            <Bar
              label="Overturned"
              value={a.overturned}
              max={lifecycleTotal}
              tone="danger"
              caption={int(a.overturned)}
            />
          </>
        ) : (
          <Empty>Knowledge exists, but no hypotheses are in play yet.</Empty>
        )}
      </Card>

      <Card title="Distortion" subtitle="Mythologized, corrupted, and unease accumulated">
        <Bar
          label="Mythologized"
          value={a.mythologized}
          max={distortionMax}
          tone="warn"
          caption={int(a.mythologized)}
        />
        <Bar
          label="Corrupted"
          value={a.corrupted}
          max={distortionMax}
          tone="danger"
          caption={int(a.corrupted)}
        />
        <Bar
          label="Unease"
          value={a.unease}
          max={distortionMax}
          tone="warn"
          caption={int(a.unease)}
        />
      </Card>

      <Card title="Most-developed summaries" subtitle="Top entries by confirmed count" span>
        {active.length > 0 ? (
          <table className="data-table">
            <thead>
              <tr>
                <th>Entry</th>
                <th>Confirmed</th>
                <th>Proposed</th>
                <th>Overturned</th>
                <th>Max depth</th>
                <th>Derived nodes</th>
              </tr>
            </thead>
            <tbody>
              {active.map(({ k, index }) => (
                <tr key={index}>
                  <td>{`#${index}`}</td>
                  <td>{int(k.confirmed)}</td>
                  <td>{int(k.proposed)}</td>
                  <td>{int(k.overturned)}</td>
                  <td>{int(k.max_depth)}</td>
                  <td>{int(k.derived_node_count)}</td>
                </tr>
              ))}
            </tbody>
          </table>
        ) : (
          <Empty>Knowledge exists, but it is still nascent — no entries have any activity yet.</Empty>
        )}
      </Card>
    </div>
  );
}
