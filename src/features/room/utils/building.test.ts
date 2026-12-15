import assert from "node:assert/strict";
import { test } from "node:test";
import { type Actor, seatActor, stepActor } from "./actor.ts";
import { findPath, freeTiles, isInBlock, isSameTile, planBuilding, type TeamSize, type Tile } from "./building-plan.ts";

const FRAME = 1 / 12;

function seeded(seed: number): () => number {
  let state = seed;
  return () => {
    state = (state * 16807) % 2147483647;
    return state / 2147483647;
  };
}

const COMPANY: TeamSize[] = [
  { directors: 1, staff: 3 },
  { directors: 0, staff: 2 },
  { directors: 2, staff: 6 },
];

/** Runs the building for a while, calling `check` with everyone after each frame. */
function run(seconds: number, isWorking: boolean, check: (actors: Actor[]) => void, start?: Actor[]) {
  const plan = planBuilding(COMPANY);
  const random = seeded(7);
  const actors = start ?? plan.seats.map((seat) => seatActor(seat, random));
  for (let time = 0; time < seconds; time += FRAME) {
    actors.forEach((actor, index) => {
      const taken = actors.filter((other) => other !== actor).map(({ spot }) => spot);
      actors[index] = stepActor(actor, isWorking, FRAME, { plan, seat: plan.seats[index], taken, mayStroll: true, random });
    });
    check(actors);
  }
  return { plan, actors };
}

test("every seat is reached from the rooms for everyone, whatever the teams", () => {
  const companies = [[], [{ directors: 0, staff: 0 }], COMPANY];
  for (let count = 1; count <= 12; count++) companies.push([{ directors: count % 5, staff: count }]);
  for (const teams of companies) {
    const plan = planBuilding(teams);
    const people = teams.reduce((sum, { directors, staff }) => sum + directors + staff, 1);
    assert.equal(plan.seats.length, people);
    assert.equal(plan.areas.length, teams.length);
    for (const seat of plan.seats) findPath(plan, plan.leisure[0], seat);
    for (const tile of plan.leisure) findPath(plan, plan.leisure[0], tile);
  }
});

test("furniture never overlaps, and everything fits in the building", () => {
  const plan = planBuilding(COMPANY);
  const floor = { x: 0, y: 0, width: plan.width, depth: plan.depth };
  const used = plan.furniture.flatMap(({ x, y, width, depth }) =>
    Array.from({ length: width * depth }, (_, index) => ({
      x: x + (index % width),
      y: y + Math.floor(index / width),
    })),
  );
  assert.equal(new Set(used.map(({ x, y }) => `${x},${y}`)).size, used.length);
  assert.ok(used.every((tile) => isInBlock(floor, tile)));
  const chairs = plan.furniture.filter(({ sprite }) => sprite.startsWith("chair"));
  for (const seat of plan.seats) assert.ok(chairs.some((chair) => isSameTile(chair, seat)), "no chair");
  for (const { isSeat, ...spot } of plan.leisure) {
    assert.equal(used.some((tile) => isSameTile(tile, spot)), isSeat);
  }
});

test("a path goes one tile at a time and avoids furniture and low walls", () => {
  const plan = planBuilding(COMPANY);
  const free = freeTiles(plan);
  const path = findPath(plan, plan.seats[0], plan.seats[8]);
  assert.ok(isSameTile(path[0], plan.seats[0]) && isSameTile(path[path.length - 1], plan.seats[8]));
  path.slice(1).forEach((tile, index) => {
    const before = path[index];
    assert.equal(Math.abs(tile.x - before.x) + Math.abs(tile.y - before.y), 1);
    const side = tile.y === before.y ? "left" : "right";
    const edge = { x: Math.max(tile.x, before.x), y: Math.max(tile.y, before.y) };
    assert.ok(!plan.dividers.some((wall) => wall.side === side && isSameTile(wall, edge)), "crossed a wall");
  });
  for (const tile of path.slice(1, -1)) assert.ok(free.some((other) => isSameTile(other, tile)));
});

test("whoever is free goes to the rooms for everyone, and sometimes back to the desk", () => {
  const visited = new Set<string>();
  const { plan } = run(900, false, (actors) => {
    const resting = actors.filter(({ path }) => path.length === 0);
    for (const { position } of resting) visited.add(`${position.x},${position.y}`);
  });
  const leisure = new Set(plan.leisure.map(({ x, y }) => `${x},${y}`));
  const desks = new Set(plan.seats.map(({ x, y }) => `${x},${y}`));
  for (const spot of visited) assert.ok(leisure.has(spot) || desks.has(spot), spot);
  assert.ok([...visited].filter((spot) => leisure.has(spot)).length > 5, "nobody went for a coffee");
});

test("whoever gets work interrupts the break and types at their own desk", () => {
  const strolling = run(25, false, () => {}).actors;
  assert.ok(strolling.some(({ motion }) => motion === "walk"));
  let previous: Tile[] = strolling.map(({ position }) => position);
  const { plan, actors } = run(
    30,
    true,
    (current) => {
      current.forEach(({ position }, index) => {
        const jump = Math.hypot(position.x - previous[index].x, position.y - previous[index].y);
        assert.ok(jump < 0.3, "moved without walking");
      });
      previous = current.map(({ position }) => position);
    },
    strolling,
  );
  actors.forEach((actor, index) => {
    assert.equal(actor.motion, "work");
    const { x, y, view, isMirrored } = plan.seats[index];
    assert.deepEqual(actor.position, { x, y });
    assert.deepEqual([actor.view, actor.isMirrored], [view, isMirrored]);
  });
});

test("whoever rests leaves the desk at once and does not come back until the break ends", () => {
  const plan = planBuilding(COMPANY);
  const random = seeded(11);
  let actor = seatActor(plan.seats[0], random);
  let walked = false;
  for (let time = 0; time < 120; time += FRAME) {
    actor = stepActor(actor, false, FRAME, { plan, seat: plan.seats[0], taken: [], mayStroll: false, isResting: true, random });
    walked ||= actor.motion === "walk";
    if (time > 60) assert.ok(!isSameTile(actor.spot, plan.seats[0]));
  }
  assert.ok(walked);
});

test("whoever is in a meeting walks to the table, sits there while it lasts and goes back to work after", () => {
  const plan = planBuilding(COMPANY);
  const random = seeded(5);
  const index = 3;
  const chair = plan.meetingSeats[0];
  let actor = seatActor(plan.seats[index], random);
  for (let time = 0; time < 60; time += FRAME) {
    actor = stepActor(actor, true, FRAME, { plan, seat: plan.seats[index], taken: [], mayStroll: true, meetingSeat: chair, random });
  }
  assert.deepEqual(actor.position, { x: chair.x, y: chair.y });
  assert.equal(actor.motion, "sit");
  for (let time = 0; time < 60; time += FRAME) {
    actor = stepActor(actor, true, FRAME, { plan, seat: plan.seats[index], taken: [], mayStroll: true, random });
  }
  assert.deepEqual(actor.position, { x: plan.seats[index].x, y: plan.seats[index].y });
  assert.equal(actor.motion, "work");
});

test("the meeting table has chairs that every seat can reach", () => {
  const plan = planBuilding(COMPANY);
  assert.ok(plan.meetingSeats.length >= 6);
  for (const chair of plan.meetingSeats) for (const seat of plan.seats) assert.ok(findPath(plan, seat, chair).length > 0);
});
