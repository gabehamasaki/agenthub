import { type BuildingPlan, type Facing, findPath, isSameTile, type Spot, type Tile } from "./building-plan.ts";

/** Tiles per second. */
const STROLL_SPEED = 1.3;
const HURRY_SPEED = 2.6;
/** Seconds in the same place between two strolls. */
const SHORTEST_PAUSE = 10;
const LONGEST_PAUSE = 45;
/** The others go back to their own desk. */
const SHARE_OF_LEISURE = 0.75;

export type Motion = "idle" | "walk" | "work" | "sit";

export interface Actor extends Facing {
  /** Where the feet are, in tiles. Whole numbers are the middle of a tile. */
  position: Tile;
  /** Still to be walked. */
  path: Tile[];
  /** Where the actor is or is going to. */
  spot: Spot;
  motion: Motion;
  /** Seconds until the next stroll. */
  pause: number;
}

export interface Surroundings {
  plan: BuildingPlan;
  seat: Spot;
  /** Where the others are or are going to. */
  taken: Tile[];
  /** False while enough people walk around already. */
  mayStroll: boolean;
  /** On a break: goes away from the desk right now and stays away. */
  isResting?: boolean;
  /** In a meeting: goes to this chair and stays there, whatever else there is to do. */
  meetingSeat?: Spot;
  random: () => number;
}

const pauseLength = (random: () => number) =>
  SHORTEST_PAUSE + random() * (LONGEST_PAUSE - SHORTEST_PAUSE);

const nearestTile = ({ x, y }: Tile): Tile => ({ x: Math.round(x), y: Math.round(y) });

export function seatActor(seat: Spot, random: () => number): Actor {
  return settle({
    position: { x: seat.x, y: seat.y },
    path: [],
    spot: seat,
    motion: "sit",
    view: seat.view,
    isMirrored: seat.isMirrored,
    pause: pauseLength(random),
  });
}

/** Whoever works goes to the desk and stays there; the others go for a coffee or a rest. */
export function stepActor(
  actor: Actor,
  isWorking: boolean,
  seconds: number,
  surroundings: Surroundings,
): Actor {
  const { seat, plan } = surroundings;
  if (surroundings.isResting) return rest(actor, seconds, surroundings);
  if (surroundings.meetingSeat) return attend(actor, seconds, surroundings.meetingSeat, plan);
  if (isWorking && !isSameTile(actor.spot, seat)) {
    return walk(headFor(actor, seat, plan), HURRY_SPEED * seconds);
  }
  if (actor.path.length > 0) {
    return walk(actor, (isWorking ? HURRY_SPEED : STROLL_SPEED) * seconds);
  }
  if (isWorking) return { ...settle(actor), motion: "work" };
  if (actor.pause > seconds) return { ...settle(actor), pause: actor.pause - seconds };
  return stroll(actor, surroundings);
}

function attend(actor: Actor, seconds: number, chair: Spot, plan: BuildingPlan): Actor {
  if (!isSameTile(actor.spot, chair)) return walk(headFor(actor, chair, plan), HURRY_SPEED * seconds);
  if (actor.path.length > 0) return walk(actor, HURRY_SPEED * seconds);
  return settle(actor);
}

function rest(actor: Actor, seconds: number, surroundings: Surroundings): Actor {
  if (actor.path.length > 0) return walk(actor, STROLL_SPEED * seconds);
  const { plan, seat, taken, random } = surroundings;
  const atDesk = isSameTile(actor.spot, seat);
  if (!atDesk && actor.pause > seconds) return { ...settle(actor), pause: actor.pause - seconds };
  const options = plan.leisure.filter(
    (spot) => ![...taken, actor.spot].some((other) => isSameTile(other, spot)),
  );
  const goal = options[Math.floor(random() * options.length)];
  const rested = { ...settle(actor), pause: pauseLength(random) };
  return goal ? headFor(rested, goal, plan) : rested;
}

function headFor(actor: Actor, spot: Spot, plan: BuildingPlan): Actor {
  const from = nearestTile(actor.path[0] ?? actor.position);
  return { ...actor, spot, path: findPath(plan, from, spot).map(({ x, y }) => ({ x, y })) };
}

function settle(actor: Actor): Actor {
  const { view, isMirrored, isSeat } = actor.spot;
  return { ...actor, view, isMirrored, motion: isSeat ? "sit" : "idle" };
}

function stroll(actor: Actor, { plan, seat, taken, mayStroll, random }: Surroundings): Actor {
  const rested = { ...settle(actor), pause: pauseLength(random) };
  if (!mayStroll) return rested;
  if (random() > SHARE_OF_LEISURE && !isSameTile(actor.spot, seat)) return headFor(rested, seat, plan);
  const options = plan.leisure.filter(
    (spot) => ![...taken, actor.spot].some((other) => isSameTile(other, spot)),
  );
  const goal = options[Math.floor(random() * options.length)];
  return goal ? headFor(rested, goal, plan) : rested;
}

function walk(actor: Actor, distance: number): Actor {
  const [next, ...rest] = actor.path;
  if (!next) return settle(actor);
  const dx = next.x - actor.position.x;
  const dy = next.y - actor.position.y;
  const left = Math.hypot(dx, dy);
  const heading = left === 0 ? actor : { ...actor, ...headTo(dx, dy) };
  if (left <= distance) return walk({ ...heading, position: next, path: rest }, distance - left);
  const share = distance / left;
  const position = { x: actor.position.x + dx * share, y: actor.position.y + dy * share };
  return { ...heading, position, motion: "walk" };
}

function headTo(dx: number, dy: number): Facing {
  if (Math.abs(dx) >= Math.abs(dy)) return dx > 0 ? { view: "front", isMirrored: false } : { view: "back", isMirrored: true };
  return dy > 0 ? { view: "front", isMirrored: true } : { view: "back", isMirrored: false };
}
