import assert from "node:assert/strict";
import { test } from "node:test";
import { type Actor, destinationOf, seatActor, stepActor } from "./actor.ts";
import { findPath, freeTiles, isSameTile, planRoom, type Tile } from "./room-plan.ts";

const FRAME = 1 / 12;

function seeded(seed: number): () => number {
  let state = seed;
  return () => {
    state = (state * 16807) % 2147483647;
    return state / 2147483647;
  };
}

/** Runs the room for a while, calling `check` with everyone after each frame. */
function run(count: number, seconds: number, isWorking: boolean, check: (actors: Actor[]) => void, start?: Actor[]) {
  const plan = planRoom(count);
  const random = seeded(7);
  const actors = start ?? plan.seats.map((seat) => seatActor(seat, random));
  for (let time = 0; time < seconds; time += FRAME) {
    actors.forEach((actor, index) => {
      const taken = actors.filter((other) => other !== actor).map(destinationOf);
      actors[index] = stepActor(actor, isWorking, FRAME, { plan, seat: plan.seats[index], taken, random });
    });
    check(actors);
  }
  return { plan, actors };
}

test("every member has a seat that can be reached from everywhere", () => {
  for (let count = 0; count <= 20; count++) {
    const plan = planRoom(count);
    assert.equal(plan.seats.length, count);
    for (const seat of plan.seats) {
      assert.ok(seat.x + 1 < plan.width && seat.y < plan.depth, `seat outside the room of ${count}`);
      for (const tile of freeTiles(plan)) findPath(plan, tile, seat);
    }
    assert.ok(freeTiles(plan).some((tile) => isSameTile(tile, plan.door)), "the door is blocked");
  }
});

test("a path goes one tile at a time and avoids furniture and the seats of others", () => {
  const plan = planRoom(4);
  const path = findPath(plan, plan.seats[0], plan.seats[3]);
  const free = freeTiles(plan);
  assert.deepEqual([path[0], path.at(-1)], [plan.seats[0], plan.seats[3]]);
  path.slice(1).forEach((tile, index) => {
    assert.equal(Math.abs(tile.x - path[index].x) + Math.abs(tile.y - path[index].y), 1);
  });
  for (const tile of path.slice(1, -1)) assert.ok(free.some((other) => isSameTile(other, tile)));
});

test("whoever is free leaves the desk and never stands on furniture", () => {
  const visited = new Set<string>();
  const { plan } = run(5, 300, false, (actors) => {
    const goals = actors.filter(({ path }) => path.length > 0).map(destinationOf);
    for (const goal of goals) {
      const near = goals.filter((other) => Math.hypot(other.x - goal.x, other.y - goal.y) < 2);
      assert.equal(near.length, 1, "two of them going to the same spot");
    }
    for (const { position, path } of actors) {
      if (path.length === 0) visited.add(`${position.x},${position.y}`);
    }
  });
  const allowed = new Set(freeTiles(plan).map(({ x, y }) => `${x},${y}`));
  const desks = new Set(plan.seats.map(({ x, y }) => `${x + 0.375},${y}`));
  for (const place of visited) assert.ok(allowed.has(place) || desks.has(place), place);
  assert.ok(visited.size > plan.seats.length + 5, "nobody strolled");
});

test("whoever gets work interrupts the stroll and types at their own desk", () => {
  const strolling = run(5, 12, false, () => {}).actors;
  assert.ok(strolling.some(({ motion }) => motion === "walk"));
  let previous: Tile[] = strolling.map(({ position }) => position);
  const { plan, actors } = run(5, 15, true, (current) => {
    current.forEach(({ position }, index) => {
      const jump = Math.hypot(position.x - previous[index].x, position.y - previous[index].y);
      assert.ok(jump < 0.3, "moved without walking");
    });
    previous = current.map(({ position }) => position);
  }, strolling);
  actors.forEach((actor, index) => {
    assert.equal(actor.motion, "work");
    assert.deepEqual(actor.position, { x: plan.seats[index].x + 0.375, y: plan.seats[index].y });
    assert.deepEqual([actor.view, actor.isMirrored], ["front", false]);
  });
});
