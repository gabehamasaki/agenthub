import type { WorkItem } from "../types/work-item.ts";
import { buildDelegations } from "./hierarchy.ts";

export const NODE_WIDTH = 220;
export const NODE_HEIGHT = 140;
const GAP_X = 120;
const GAP_Y = 28;
const MARGIN = 24;

/** The user, who hands work to the CEO, has no agent behind them. */
export const USER_NODE = "user";

export interface FlowPerson {
  id: string;
  reportsTo: string | null;
}

export interface FlowNode {
  id: string;
  x: number;
  y: number;
  /** What this node holds and is still open. */
  open: WorkItem[];
}

export interface FlowEdge {
  from: string;
  to: string;
  openCount: number;
}

export interface FlowLayout {
  nodes: FlowNode[];
  edges: FlowEdge[];
  width: number;
  height: number;
}

function depthOf(id: string, people: FlowPerson[]): number {
  let depth = 1;
  let current = people.find((person) => person.id === id);
  // The guard stops a loop in a corrupt chart.
  while (current?.reportsTo && depth <= people.length) {
    depth += 1;
    current = people.find((person) => person.id === current?.reportsTo);
  }
  return depth;
}

/** Columns by depth in the org chart, from the user on the left, with only who has open work or hands it out. */
export function layoutFlow(items: WorkItem[], people: FlowPerson[]): FlowLayout {
  const delegations = buildDelegations(items).filter(
    ({ assigneeId, reporterId }) => assigneeId !== null && assigneeId !== reporterId,
  );
  const edges = delegations.map(({ reporterId, assigneeId, open }) => ({
    from: reporterId ?? USER_NODE,
    to: assigneeId as string,
    openCount: open.length,
  }));
  const ids = [...new Set(edges.flatMap(({ from, to }) => [from, to]))];
  const columns = new Map<number, string[]>();
  for (const id of ids) {
    const depth = id === USER_NODE ? 0 : depthOf(id, people);
    columns.set(depth, [...(columns.get(depth) ?? []), id]);
  }
  const depths = [...columns.keys()].sort((a, b) => a - b);
  const tallest = Math.max(0, ...[...columns.values()].map((column) => column.length));
  const height = MARGIN * 2 + tallest * NODE_HEIGHT + Math.max(0, tallest - 1) * GAP_Y;
  const nodes = depths.flatMap((depth, columnIndex) => {
    const column = columns.get(depth) ?? [];
    const columnHeight = column.length * NODE_HEIGHT + (column.length - 1) * GAP_Y;
    return column.map((id, index) => ({
      id,
      x: MARGIN + columnIndex * (NODE_WIDTH + GAP_X),
      y: (height - columnHeight) / 2 + index * (NODE_HEIGHT + GAP_Y),
      open: delegations.filter(({ assigneeId }) => assigneeId === id).flatMap(({ open }) => open),
    }));
  });
  const width = MARGIN * 2 + depths.length * NODE_WIDTH + Math.max(0, depths.length - 1) * GAP_X;
  return { nodes, edges, width, height };
}
