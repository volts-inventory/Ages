// The props every tab receives: the latest committed render-state snapshot plus the run header and
// cell geometry (for the map). Tabs are pure views over this snapshot.

import type { Geometry, HeaderLine, RenderStateLine } from "../feed/types";

export interface TabProps {
  rs: RenderStateLine;
  header?: HeaderLine;
  geometry?: Geometry;
}
