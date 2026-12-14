import { findPath, freeTiles, isSameTile, type RoomPlan, type Tile } from "./room-plan.ts";

/** Tiles per second. */
const STROLL_SPEED = 1.3;
const HURRY_SPEED = 2.6;
/** Seconds standing between two strolls. */
const SHORTEST_PAUSE = 5;
const LONGEST_PAUSE = 25;
/** In tiles. Any closer, and one would stand in front of the other. */
const PERSONAL_SPACE = 2;
/** How much closer to the desk than the middle of the tile, so that the hands reach the laptop. */
const DESK_REACH = 0.375;

export type Motion = "idle" | "walk" | "work";

export interface Actor {
  /** Where the feet are, in tiles. Whole numbers are the middle of a tile. */
  position: Tile;
  /** Still to be walked. */
  path: Tile[];
  motion: Motion;
  view: "front" | "back";
  isMirrored: boolean;
  /** Seconds until the next stroll. */
  pause: number;
}

export interface Surroundings {
  plan: RoomPlan;
  seat: Tile;
  /** Where the others are or are going to. */
  taken: Tile[];
  random: () => number;
}

const pauseLength = (random: () => number) =>
  SHORTEST_PAUSE + random() * (LONGEST_PAUSE - SHORTEST_PAUSE);

const atDesk = (seat: Tile): Tile => ({ x: seat.x + DESK_REACH, y: seat.y });

const nearestTile = ({ x, y }: Tile): Tile => ({ x: Math.round(x), y: Math.round(y) });

export function seatActor(seat: Tile, random: () => number): Actor {
  return {
    position: atDesk(seat),
    path: [],
    motion: "idle",
    view: "front",
    isMirrored: false,
    pause: pauseLength(random),
  };
}

export const destinationOf = (actor: Actor): Tile => nearestTile(actor.path.at(-1) ?? actor.position);

/** Whoever works goes to the desk and stays there; the others stroll around the office. */
export function stepActor(
  actor: Actor,
  isWorking: boolean,
  seconds: number,
  surroundings: Surroundings,
): Actor {
  const { seat, plan } = surroundings;
  if (isWorking && !isSameTile(destinationOf(actor), seat)) {
    const way = findPath(plan, nearestTile(actor.path[0] ?? actor.position), seat);
    return walk({ ...actor, path: [...way, atDesk(seat)] }, HURRY_SPEED * seconds);
  }
  if (actor.path.length > 0) {
    return walk(actor, (isWorking ? HURRY_SPEED : STROLL_SPEED) * seconds);
  }
  if (isWorking) return { ...actor, motion: "work", view: "front", isMirrored: false };
  if (actor.pause > seconds) return { ...actor, motion: "idle", pause: actor.pause - seconds };
  return stroll(actor, surroundings);
}

function stroll(actor: Actor, { plan, taken, random }: Surroundings): Actor {
  const options = freeTiles(plan).filter(
    (tile) => !taken.some((other) => Math.hypot(other.x - tile.x, other.y - tile.y) < PERSONAL_SPACE),
  );
  const goal = options[Math.floor(random() * options.length)];
  const rested = { ...actor, motion: "idle" as const, pause: pauseLength(random) };
  if (!goal) return rested;
  return { ...rested, path: findPath(plan, nearestTile(actor.position), goal) };
}

function walk(actor: Actor, distance: number): Actor {
  const [next, ...rest] = actor.path;
  if (!next) return { ...actor, motion: "idle" };
  const dx = next.x - actor.position.x;
  const dy = next.y - actor.position.y;
  const left = Math.hypot(dx, dy);
  const heading = left === 0 ? actor : { ...actor, ...headTo(dx, dy) };
  if (left <= distance) return walk({ ...heading, position: next, path: rest }, distance - left);
  const share = distance / left;
  const position = { x: actor.position.x + dx * share, y: actor.position.y + dy * share };
  return { ...heading, position, motion: "walk" };
}

/** The sprites face down-right and up-right; mirrored, they face down-left and up-left. */
function headTo(dx: number, dy: number): Pick<Actor, "view" | "isMirrored"> {
  if (Math.abs(dx) >= Math.abs(dy)) return dx > 0 ? { view: "front", isMirrored: false } : { view: "back", isMirrored: true };
  return dy > 0 ? { view: "front", isMirrored: true } : { view: "back", isMirrored: false };
}
