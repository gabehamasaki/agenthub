import type { Sprites } from "../api/sprites";
import type { CharacterOutfit } from "../types/room-member";
import type { Actor, Motion } from "./actor";
import type { Furniture, RoomPlan, Tile } from "./room-plan";

const TILE_WIDTH = 64;
const TILE_HEIGHT = 32;
const HALF = TILE_WIDTH / 2;
const WALL = { width: 32, height: 112, rise: 96 };

export const CHARACTER = { width: 64, height: 80, feet: 73 };

/** Frames of each motion in the strip, in the order of `art/source/characters/_poses.ts`. */
const FRAMES_PER_MOTION = 4;
const MOTIONS: Motion[] = ["idle", "walk", "work"];
const FRAMES_PER_SECOND: Record<Motion, number> = { idle: 3, walk: 7, work: 6 };

export const roomSize = ({ width, depth }: RoomPlan) => ({
  width: (width + depth) * HALF,
  height: ((width + depth) * TILE_HEIGHT) / 2 + WALL.rise,
});

/** The top corner of a tile, in pixels of the art. */
function cornerOf(plan: RoomPlan, { x, y }: Tile): Tile {
  return { x: (plan.depth + x - y) * HALF, y: WALL.rise + ((x + y) * TILE_HEIGHT) / 2 };
}

/** Where the feet of whoever stands at `position` are, in pixels of the art. */
export function feetAt(plan: RoomPlan, position: Tile): Tile {
  const corner = cornerOf(plan, position);
  return { x: Math.round(corner.x), y: Math.round(corner.y + TILE_HEIGHT / 2) };
}

/** Walls and floor, which never change while the room is open. */
export function drawBackground(plan: RoomPlan, sprites: Sprites): HTMLCanvasElement {
  const canvas = document.createElement("canvas");
  Object.assign(canvas, roomSize(plan));
  const context = getContext(canvas);
  const drawWall = (image: HTMLImageElement, side: "left" | "right", along: number) => {
    const corner = cornerOf(plan, side === "left" ? { x: 0, y: along } : { x: along, y: 0 });
    const frame = side === "left" ? 0 : WALL.width;
    const left = side === "left" ? corner.x - WALL.width : corner.x;
    const top = corner.y + TILE_HEIGHT / 2 - WALL.height;
    context.drawImage(image, frame, 0, WALL.width, WALL.height, left, top, WALL.width, WALL.height);
  };
  for (let y = 0; y < plan.depth; y++) {
    drawWall(y === plan.door.y ? sprites.door : sprites.wall, "left", y);
  }
  for (let x = 0; x < plan.width; x++) drawWall(sprites.wall, "right", x);
  for (let index = 0; index < plan.width * plan.depth; index++) {
    const tile = { x: index % plan.width, y: Math.floor(index / plan.width) };
    const corner = cornerOf(plan, tile);
    context.drawImage(sprites.floor, corner.x - HALF, corner.y);
  }
  return canvas;
}

/** A character as it appears in the picture. */
export interface Character {
  outfit: CharacterOutfit;
  /** In the strip of the outfit. */
  frame: number;
  isMirrored: boolean;
  feet: Tile;
}

/**
 * `time` is in seconds. `lead` is how many poses ahead of the others this character is: they
 * differ, but still change at the same moment, so a quiet room is seldom drawn again.
 */
export function poseCharacter(
  plan: RoomPlan,
  outfit: CharacterOutfit,
  actor: Actor,
  time: number,
  lead: number,
): Character {
  const first = MOTIONS.indexOf(actor.motion) + (actor.view === "back" ? MOTIONS.length : 0);
  const step = (Math.floor(time * FRAMES_PER_SECOND[actor.motion]) + lead) % FRAMES_PER_MOTION;
  return {
    outfit,
    frame: first * FRAMES_PER_MOTION + step,
    isMirrored: actor.isMirrored,
    feet: feetAt(plan, actor.position),
  };
}

export function drawScene(
  context: CanvasRenderingContext2D,
  background: HTMLCanvasElement,
  plan: RoomPlan,
  sprites: Sprites,
  characters: Character[],
): void {
  context.clearRect(0, 0, background.width, background.height);
  context.drawImage(background, 0, 0);
  // Whatever stands lower on the screen is closer, and covers the rest.
  const layers = [
    ...plan.furniture.map((item) => ({
      middle: feetAt(plan, { x: item.x + (item.width - 1) / 2, y: item.y + (item.depth - 1) / 2 }).y,
      draw: () => drawFurniture(context, plan, sprites.furniture[item.sprite], item),
    })),
    ...characters.map((character) => ({
      middle: character.feet.y,
      draw: () => drawCharacter(context, sprites.characters[character.outfit], character),
    })),
  ];
  layers.sort((a, b) => a.middle - b.middle);
  for (const layer of layers) layer.draw();
}

/** The last row of the image is the front corner of the footprint. */
function drawFurniture(
  context: CanvasRenderingContext2D,
  plan: RoomPlan,
  image: HTMLImageElement,
  item: Furniture,
): void {
  const front = cornerOf(plan, { x: item.x + item.width, y: item.y + item.depth });
  context.drawImage(image, front.x - item.width * HALF, front.y - image.height);
}

function drawCharacter(
  context: CanvasRenderingContext2D,
  strip: HTMLImageElement,
  { frame, isMirrored, feet }: Character,
): void {
  const { width, height } = CHARACTER;
  context.save();
  context.translate(feet.x, feet.y - CHARACTER.feet);
  if (isMirrored) context.scale(-1, 1);
  context.drawImage(strip, frame * width, 0, width, height, -width / 2, 0, width, height);
  context.restore();
}

export function getContext(canvas: HTMLCanvasElement): CanvasRenderingContext2D {
  const context = canvas.getContext("2d");
  if (!context) throw new Error("This webview cannot draw on a canvas");
  return context;
}
