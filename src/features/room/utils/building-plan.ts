/** Floor coordinates: `x` goes down-right on the screen and `y` goes down-left. */
export interface Tile {
  x: number;
  y: number;
}

interface Block extends Tile {
  width: number;
  depth: number;
}

/** The sprites face down-right and up-right; mirrored, they face down-left and up-left. */
export interface Facing {
  view: "front" | "back";
  isMirrored: boolean;
}

/** Where someone stays for a while. */
export interface Spot extends Tile, Facing {
  isSeat: boolean;
}

export type FurnitureSprite =
  | "desk"
  | "desk-back"
  | "ceo-desk"
  | "chair"
  | "chair-back"
  | "sofa"
  | "booth"
  | "booth-back"
  | "pub-table"
  | "coffee-table"
  | "cafe-table"
  | "meeting-table"
  | "reception"
  | "copier"
  | "plant"
  | "bookshelf"
  | "counter"
  | "fridge"
  | "vending"
  | "arcade"
  | "water-cooler";

export interface Furniture extends Block {
  sprite: FurnitureSprite;
  isMirrored: boolean;
}

/** The up-left or the up-right edge of a tile. */
export type Side = "left" | "right";

/** A low wall that nobody crosses. */
export interface Divider extends Tile {
  side: Side;
}

export type FloorSprite = "floor" | "floor-wood" | "floor-tile" | "floor-carpet";
export type WallSprite = "wall" | "door" | "window" | "board";

export interface TeamSize {
  /** They manage someone of the team, so each one gets an office. */
  directors: number;
  staff: number;
}

export interface BuildingPlan {
  width: number;
  depth: number;
  /** The CEO's, then those of each team: the directors first. Each has a chair and faces its desk. */
  seats: Spot[];
  /** One per team, in order. */
  areas: Block[];
  furniture: Furniture[];
  dividers: Divider[];
  /** What is not here has the common floor. */
  floors: (Block & { sprite: FloorSprite })[];
  /** What is not here is a bare wall. */
  walls: { side: Side; along: number; sprite: WallSprite }[];
  /** Where whoever is in a meeting sits. */
  meetingSeats: Spot[];
  /** Where whoever has nothing to do spends time. */
  leisure: Spot[];
}

const RIGHT: Facing = { view: "front", isMirrored: false };
const LEFT: Facing = { view: "back", isMirrored: true };
const DOWN: Facing = { view: "front", isMirrored: true };
const UP: Facing = { view: "back", isMirrored: false };

const WIDTH = 18;
/** The rooms for everyone, along the up-right wall. */
const CEO_OFFICE: Block = { x: 0, y: 0, width: 4, depth: 5 };
const MEETING_ROOM: Block = { x: 4, y: 0, width: 5, depth: 5 };
const CAFETERIA: Block = { x: 9, y: 0, width: 5, depth: 5 };
const PUB: Block = { x: 14, y: 0, width: 4, depth: 5 };
const HALL_DEPTH = 3;
const AREAS_START = CEO_OFFICE.depth + HALL_DEPTH;

const AREAS_PER_ROW = 2;
const AREA_WIDTH = WIDTH / AREAS_PER_ROW;
/** Two desks face to face between their seats, or the office of a director. */
const CELL = { width: 4, depth: 2 };
const CELLS_PER_ROW = 2;
/** With the aisle in front of the desks, and the one between the two cells. */
const ROW_DEPTH = CELL.depth + 1;
const CELL_STEP = CELL.width + 1;

const place = (sprite: FurnitureSprite, x: number, y: number, width = 1, depth = 1): Furniture => ({
  sprite,
  x,
  y,
  width,
  depth,
  isMirrored: false,
});

const seatAt = (x: number, y: number, facing: Facing): Spot => ({ x, y, ...facing, isSeat: true });
const standAt = (x: number, y: number, facing: Facing): Spot => ({ x, y, ...facing, isSeat: false });

const chairAt = ({ x, y, view, isMirrored }: Spot): Furniture => ({
  ...place(view === "front" ? "chair" : "chair-back", x, y),
  isMirrored,
});

const range = (length: number) => Array.from({ length }, (_, index) => index);

/** `doorway` is the tile, counted from the left, without a low wall in front. */
function frontOf({ x, y, width, depth }: Block, doorway: number): Divider[] {
  return range(width)
    .filter((step) => step !== doorway)
    .map((step) => ({ x: x + step, y: y + depth, side: "right" }));
}

const besides = ({ x, y, width, depth }: Block): Divider[] =>
  range(depth).map((step) => ({ x: x + width, y: y + step, side: "left" }));

const CEO_SEAT = seatAt(1, 1, RIGHT);
const CAFE_CHAIRS = [seatAt(12, 2, DOWN), seatAt(12, 4, UP)];
/** Around the meeting table, the CEO's side first. */
const MEETING_CHAIRS = [
  ...[5, 6, 7].map((x) => seatAt(x, 1, DOWN)),
  ...[5, 6, 7].map((x) => seatAt(x, 4, UP)),
];
const CHAIRS = [
  CEO_SEAT,
  // Whoever comes to talk to the CEO.
  seatAt(3, 1, LEFT),
  seatAt(3, 2, LEFT),
  ...MEETING_CHAIRS,
  ...CAFE_CHAIRS,
  // At the reception.
  seatAt(3, 5, DOWN),
];

const SHARED_FURNITURE = [
  ...CHAIRS.map(chairAt),
  place("bookshelf", 0, 0),
  place("ceo-desk", 2, 1, 1, 2),
  place("plant", 3, 0),
  place("plant", 0, 4),
  place("meeting-table", 5, 2, 3, 2),
  place("plant", 8, 0),
  place("fridge", 9, 0),
  place("counter", 10, 0, 2, 1),
  place("vending", 12, 0),
  place("water-cooler", 13, 0),
  place("sofa", 9, 2, 1, 2),
  place("coffee-table", 10, 2, 1, 2),
  place("cafe-table", 12, 3),
  place("arcade", 14, 0),
  place("bookshelf", 17, 0),
  place("booth", 14, 2, 1, 2),
  place("pub-table", 15, 2, 1, 2),
  place("booth-back", 16, 2, 1, 2),
  place("plant", 0, 5),
  place("reception", 2, 6, 3, 1),
  place("copier", 8, 5),
];

const SHARED_LEISURE = [
  seatAt(9, 2, RIGHT),
  seatAt(9, 3, RIGHT),
  ...CAFE_CHAIRS,
  seatAt(14, 2, RIGHT),
  seatAt(14, 3, RIGHT),
  seatAt(16, 2, LEFT),
  seatAt(16, 3, LEFT),
  standAt(10, 1, UP),
  standAt(12, 1, UP),
  standAt(14, 1, UP),
  standAt(8, 6, UP),
];

const rowsOf = ({ directors, staff }: TeamSize) =>
  Math.max(1, Math.ceil((directors + Math.ceil(staff / 2)) / CELLS_PER_ROW));

function planArea({ x, y }: Tile, rows: number, { directors, staff }: TeamSize) {
  const cells = range(rows * CELLS_PER_ROW).map((index) => ({
    x: x + (index % CELLS_PER_ROW) * CELL_STEP,
    y: y + Math.floor(index / CELLS_PER_ROW) * ROW_DEPTH,
    ...CELL,
  }));
  const offices = cells.slice(0, directors);
  const pairs = cells.slice(directors);
  const directorSeats = offices.map((office) => seatAt(office.x, office.y, RIGHT));
  const staffSeats = pairs.flatMap((pair) => [
    seatAt(pair.x, pair.y, RIGHT),
    seatAt(pair.x + 3, pair.y, LEFT),
  ]);
  const guestSeats = offices.map((office) => seatAt(office.x + 2, office.y, LEFT));
  const isInside = (office: Block) => office.x === x;
  return {
    block: { x, y, width: AREA_WIDTH, depth: rows * ROW_DEPTH },
    seats: [...directorSeats, ...staffSeats.slice(0, staff)],
    furniture: [
      ...[...directorSeats, ...guestSeats, ...staffSeats].map(chairAt),
      ...offices.flatMap((office) => [
        place("desk", office.x + 1, office.y, 1, 2),
        place("plant", office.x + 3, office.y),
      ]),
      ...pairs.flatMap((pair) => [
        place("desk", pair.x + 1, pair.y, 1, 2),
        place("desk-back", pair.x + 2, pair.y, 1, 2),
      ]),
    ],
    dividers: [
      ...offices.flatMap((office) => frontOf(office, 0)),
      ...offices.filter(isInside).flatMap(besides),
    ],
    floors: offices.map((office) => ({ ...office, sprite: "floor-carpet" as const })),
  };
}

/** Fills the place of a team when their number is odd. */
function planNook({ x, y }: Tile) {
  const chairs = [seatAt(x + 4, y, LEFT), seatAt(x + 4, y + 1, LEFT)];
  return {
    rug: { x: x + 2, y, width: 5, depth: 3, sprite: "floor-wood" as const },
    furniture: [
      place("sofa", x + 2, y, 1, 2),
      place("coffee-table", x + 3, y, 1, 2),
      ...chairs.map(chairAt),
      place("plant", x + 6, y),
    ],
    leisure: [seatAt(x + 2, y, RIGHT), seatAt(x + 2, y + 1, RIGHT), ...chairs],
  };
}

/** Keeps the desks of two teams side by side apart. */
const betweenAreas = (y: number, rows: number): Divider[] =>
  range(rows).flatMap((row) => besides({ x: 0, y: y + row * ROW_DEPTH, width: AREA_WIDTH, depth: CELL.depth }));

export function planBuilding(teams: TeamSize[]): BuildingPlan {
  const areas: ReturnType<typeof planArea>[] = [];
  const separators: Divider[] = [];
  let y = AREAS_START;
  let nook: ReturnType<typeof planNook> | null = null;
  for (let first = 0; first < teams.length; first += AREAS_PER_ROW) {
    const sizes = teams.slice(first, first + AREAS_PER_ROW);
    const rows = Math.max(...sizes.map(rowsOf));
    areas.push(...sizes.map((team, column) => planArea({ x: column * AREA_WIDTH, y }, rows, team)));
    separators.push(...betweenAreas(y, rows));
    if (sizes.length < AREAS_PER_ROW) nook = planNook({ x: AREA_WIDTH, y });
    // One more aisle, for the signs.
    y += rows * ROW_DEPTH + 1;
  }
  const windowsOnTheLeft = range(y - AREAS_START)
    .filter((step) => step % 3 === 1)
    .map((step) => AREAS_START + step);
  return {
    width: WIDTH,
    depth: y,
    seats: [CEO_SEAT, ...areas.flatMap(({ seats }) => seats)],
    areas: areas.map(({ block }) => block),
    furniture: [
      ...SHARED_FURNITURE,
      ...areas.flatMap(({ furniture }) => furniture),
      ...(nook?.furniture ?? []),
    ],
    dividers: [
      ...[CEO_OFFICE, MEETING_ROOM, CAFETERIA].flatMap(besides),
      ...frontOf(CEO_OFFICE, 2),
      // Open in front of the chairs, so that all of them can be reached from the hall.
      ...frontOf(MEETING_ROOM, 0).filter(({ x }) => x === MEETING_ROOM.x + MEETING_ROOM.width - 1),
      ...separators,
      ...areas.flatMap(({ dividers }) => dividers),
    ],
    floors: [
      { ...CEO_OFFICE, sprite: "floor-carpet" },
      { ...MEETING_ROOM, sprite: "floor-wood" },
      { ...CAFETERIA, sprite: "floor-tile" },
      { ...PUB, sprite: "floor-wood" },
      ...areas.flatMap(({ floors }) => floors),
      ...(nook ? [nook.rug] : []),
    ],
    walls: [
      ...[1, 2, 10, 11, 15, 16].map((along) => ({ side: "right", along, sprite: "window" }) as const),
      ...[5, 6].map((along) => ({ side: "right", along, sprite: "board" }) as const),
      ...[2, ...windowsOnTheLeft].map((along) => ({ side: "left", along, sprite: "window" }) as const),
      { side: "left", along: AREAS_START - 1, sprite: "door" },
    ],
    meetingSeats: MEETING_CHAIRS,
    leisure: [...SHARED_LEISURE, ...(nook?.leisure ?? [])],
  };
}

export const isSameTile = (a: Tile, b: Tile) => a.x === b.x && a.y === b.y;

export const isInBlock = (block: Block, { x, y }: Tile) =>
  x >= block.x && x < block.x + block.width && y >= block.y && y < block.y + block.depth;

/** Where anyone may walk: every seat has furniture under it. */
export function freeTiles(plan: BuildingPlan): Tile[] {
  return range(plan.width * plan.depth)
    .map((index) => ({ x: index % plan.width, y: Math.floor(index / plan.width) }))
    .filter((tile) => !plan.furniture.some((item) => isInBlock(item, tile)));
}

const keyOf = ({ x, y }: Tile) => `${x},${y}`;

/** The shortest way, with both ends included. Goes around furniture, low walls and the seats of others. */
export function findPath(plan: BuildingPlan, from: Tile, to: Tile): Tile[] {
  const open = new Set([...freeTiles(plan), to].map(keyOf));
  const walls = new Set(plan.dividers.map((divider) => `${keyOf(divider)},${divider.side}`));
  const cameFrom = new Map<string, Tile | null>([[keyOf(from), null]]);
  const line = [from];
  // Tiles are added while the line is walked, in order of distance.
  for (const tile of line) {
    if (isSameTile(tile, to)) return traceBack(cameFrom, tile);
    const { x, y } = tile;
    const steps = [
      { next: { x: x + 1, y }, wall: `${x + 1},${y},left` },
      { next: { x: x - 1, y }, wall: `${x},${y},left` },
      { next: { x, y: y + 1 }, wall: `${x},${y + 1},right` },
      { next: { x, y: y - 1 }, wall: `${x},${y},right` },
    ].filter(({ next, wall }) => open.has(keyOf(next)) && !walls.has(wall) && !cameFrom.has(keyOf(next)));
    for (const { next } of steps) {
      cameFrom.set(keyOf(next), tile);
      line.push(next);
    }
  }
  throw new Error(`No way from ${keyOf(from)} to ${keyOf(to)}`);
}

function traceBack(cameFrom: Map<string, Tile | null>, end: Tile): Tile[] {
  const path: Tile[] = [];
  for (let tile: Tile | null = end; tile; tile = cameFrom.get(keyOf(tile)) ?? null) path.unshift(tile);
  return path;
}
