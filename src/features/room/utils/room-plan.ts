/** Floor coordinates: `x` goes down-right on the screen and `y` goes down-left. */
export interface Tile {
  x: number;
  y: number;
}

export interface Furniture extends Tile {
  sprite: "desk" | "sofa" | "plant";
  width: number;
  depth: number;
}

export interface RoomPlan {
  width: number;
  depth: number;
  /** One per member, in order. The desk is on the next tile down-right. */
  seats: Tile[];
  furniture: Furniture[];
  door: Tile;
}

/** Seat, desk and aisle. */
const WORKSTATION_WIDTH = 3;
/** Desks and the aisle in front of them. */
const ROW_DEPTH = 2;
const LOUNGE_DEPTH = 2;

export function planRoom(memberCount: number): RoomPlan {
  const columns = Math.max(2, Math.round(Math.sqrt(memberCount)));
  const rows = Math.max(2, Math.ceil(memberCount / columns));
  const width = columns * WORKSTATION_WIDTH;
  const loungeStart = rows * ROW_DEPTH;
  const seats = Array.from({ length: memberCount }, (_, index) => ({
    x: (index % columns) * WORKSTATION_WIDTH,
    y: Math.floor(index / columns) * ROW_DEPTH,
  }));
  return {
    width,
    depth: loungeStart + LOUNGE_DEPTH,
    seats,
    furniture: [
      ...seats.map(({ x, y }): Furniture => ({ sprite: "desk", x: x + 1, y, width: 1, depth: 1 })),
      { sprite: "plant", x: width - 1, y: 0, width: 1, depth: 1 },
      { sprite: "sofa", x: 0, y: loungeStart, width: 1, depth: 2 },
    ],
    door: { x: 0, y: loungeStart - 1 },
  };
}

export const isSameTile = (a: Tile, b: Tile) => a.x === b.x && a.y === b.y;

function isFurnished(plan: RoomPlan, { x, y }: Tile): boolean {
  return plan.furniture.some(
    (item) => x >= item.x && x < item.x + item.width && y >= item.y && y < item.y + item.depth,
  );
}

/** Where anyone may stand, which leaves out the seats. */
export function freeTiles(plan: RoomPlan): Tile[] {
  return Array.from({ length: plan.width * plan.depth }, (_, index) => ({
    x: index % plan.width,
    y: Math.floor(index / plan.width),
  })).filter(
    (tile) => !isFurnished(plan, tile) && !plan.seats.some((seat) => isSameTile(seat, tile)),
  );
}

/** The shortest way, with both ends included. Goes around furniture and the seats of others. */
export function findPath(plan: RoomPlan, from: Tile, to: Tile): Tile[] {
  const open = [...freeTiles(plan), to];
  const cameFrom = new Map<Tile, Tile | null>([[from, null]]);
  // Tiles are added while the map is walked, in order of distance.
  for (const tile of cameFrom.keys()) {
    if (isSameTile(tile, to)) return traceBack(cameFrom, tile);
    for (const next of open) {
      const isNeighbor = Math.abs(next.x - tile.x) + Math.abs(next.y - tile.y) === 1;
      if (isNeighbor && !cameFrom.has(next)) cameFrom.set(next, tile);
    }
  }
  throw new Error(`No way from ${from.x},${from.y} to ${to.x},${to.y}`);
}

function traceBack(cameFrom: Map<Tile, Tile | null>, end: Tile): Tile[] {
  const path: Tile[] = [];
  for (let tile: Tile | null = end; tile; tile = cameFrom.get(tile) ?? null) path.unshift(tile);
  return path;
}
