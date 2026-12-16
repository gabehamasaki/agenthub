import type { Sprites } from "../api/sprites";
import type { Actor, Motion } from "./actor";
import { type BuildingPlan, type Divider, type Furniture, type FurnitureSprite, isInBlock, type Side, type Tile } from "./building-plan";

const TILE_WIDTH = 64;
const TILE_HEIGHT = 32;
const HALF = TILE_WIDTH / 2;
const WALL = { width: 32, height: 112, rise: 96 };

export const CHARACTER = { width: 64, height: 80, feet: 73 };

/** Frames of each motion in the strip, in the order of `art/source/characters/_poses.ts`. */
const FRAMES_PER_MOTION = 4;
const MOTIONS: Motion[] = ["idle", "walk", "work", "sit"];
const FRAMES_PER_SECOND: Record<Motion, number> = { idle: 3, walk: 7, work: 6, sit: 3 };

/** How much higher whoever sits is, in pixels of the art. */
const SEAT_LIFT = 4;
/** Their back is against the wall, so whoever sits covers the whole piece. */
const SEATS_FROM_THE_FRONT: FurnitureSprite[] = ["chair", "sofa", "booth"];
/** Their back covers whoever sits. */
const SEATS_FROM_BEHIND: FurnitureSprite[] = ["chair-back", "booth-back"];

export const roomSize = ({ width, depth }: BuildingPlan) => ({
  width: (width + depth) * HALF,
  height: ((width + depth) * TILE_HEIGHT) / 2 + WALL.rise,
});

/** The top corner of a tile, in pixels of the art. */
function cornerOf(plan: BuildingPlan, { x, y }: Tile): Tile {
  return { x: (plan.depth + x - y) * HALF, y: WALL.rise + ((x + y) * TILE_HEIGHT) / 2 };
}

/** Where the feet of whoever stands at `position` are, in pixels of the art. */
export function feetAt(plan: BuildingPlan, position: Tile): Tile {
  const corner = cornerOf(plan, position);
  return { x: Math.round(corner.x), y: Math.round(corner.y + TILE_HEIGHT / 2) };
}

/** Walls and floor, which never change while the room is open. */
export function drawBackground(plan: BuildingPlan, sprites: Sprites): HTMLCanvasElement {
  const canvas = document.createElement("canvas");
  Object.assign(canvas, roomSize(plan));
  const context = getContext(canvas);
  const drawWall = (side: Side, along: number) => {
    const { sprite } = plan.walls.find((wall) => wall.side === side && wall.along === along) ?? { sprite: "wall" };
    const corner = cornerOf(plan, side === "left" ? { x: 0, y: along } : { x: along, y: 0 });
    const frame = side === "left" ? 0 : WALL.width;
    const left = side === "left" ? corner.x - WALL.width : corner.x;
    const top = corner.y + TILE_HEIGHT / 2 - WALL.height;
    context.drawImage(sprites.walls[sprite], frame, 0, WALL.width, WALL.height, left, top, WALL.width, WALL.height);
  };
  for (let y = 0; y < plan.depth; y++) drawWall("left", y);
  for (let x = 0; x < plan.width; x++) drawWall("right", x);
  for (let index = 0; index < plan.width * plan.depth; index++) {
    const tile = { x: index % plan.width, y: Math.floor(index / plan.width) };
    const corner = cornerOf(plan, tile);
    const { sprite } = plan.floors.find((floor) => isInBlock(floor, tile)) ?? { sprite: "floor" };
    context.drawImage(sprites.floors[sprite], corner.x - HALF, corner.y);
  }
  return canvas;
}

/** A character as it appears in the picture. */
export interface Character {
  outfit: string;
  /** In the strip of the outfit. */
  frame: number;
  isMirrored: boolean;
  feet: Tile;
  /** See `Layer`. */
  middle: number;
}

/**
 * `time` is in seconds. `lead` is how many poses ahead of the others this character is: they
 * differ, but still change at the same moment, so a quiet room is seldom drawn again.
 */
export function poseCharacter(
  plan: BuildingPlan,
  outfit: string,
  actor: Actor,
  time: number,
  lead: number,
): Character {
  const first = MOTIONS.indexOf(actor.motion) + (actor.view === "back" ? MOTIONS.length : 0);
  const step = (Math.floor(time * FRAMES_PER_SECOND[actor.motion]) + lead) % FRAMES_PER_MOTION;
  const isSitting = actor.motion === "sit" || actor.motion === "work";
  const { x, y } = feetAt(plan, actor.position);
  return {
    outfit,
    frame: first * FRAMES_PER_MOTION + step,
    isMirrored: actor.isMirrored,
    feet: { x, y: isSitting ? y - SEAT_LIFT : y },
    middle: y + 1,
  };
}

export interface Area {
  left: number;
  top: number;
  width: number;
  height: number;
}

interface Layer {
  /** Whatever stands lower on the screen is closer, and covers the rest. */
  middle: number;
  /** Where it draws, in pixels of the art. */
  area: Area;
  draw: (context: CanvasRenderingContext2D) => void;
}

export const overlap = (a: Area, b: Area) =>
  a.left < b.left + b.width && b.left < a.left + a.width && a.top < b.top + b.height && b.top < a.top + a.height;

/** Furniture and low walls, which never move while the building is open. */
export function layFurniture(plan: BuildingPlan, sprites: Sprites): Layer[] {
  return [
    ...plan.furniture.flatMap((item) => furnitureLayers(plan, sprites.furniture[item.sprite], item)),
    ...plan.dividers.map((divider) => dividerLayer(plan, sprites.divider, divider)),
  ];
}

export const areaOf = ({ feet }: Character): Area => ({
  left: feet.x - CHARACTER.width / 2,
  top: feet.y - CHARACTER.feet,
  width: CHARACTER.width,
  height: CHARACTER.height,
});

/**
 * A patch with an edge between two screen pixels is blended by the canvas, so the redrawn border
 * is never fully opaque or fully cleared and leaves a faint line at every step. Growing it to
 * whole screen pixels makes the clear and the copy of the background cover exactly the same pixels.
 */
function alignToPixels(context: CanvasRenderingContext2D, { left, top, width, height }: Area): Area {
  const { a: scale, e: offsetX, f: offsetY } = context.getTransform();
  const first = { x: Math.floor(left * scale + offsetX), y: Math.floor(top * scale + offsetY) };
  const last = { x: Math.ceil((left + width) * scale + offsetX), y: Math.ceil((top + height) * scale + offsetY) };
  return {
    left: (first.x - offsetX) / scale,
    top: (first.y - offsetY) / scale,
    width: (last.x - first.x) / scale,
    height: (last.y - first.y) / scale,
  };
}

/**
 * Draws again only around whoever changed, since the whole building costs too much to draw at
 * every frame. Without `before`, draws everything. Nothing outside `visible` is drawn.
 */
export function drawScene(
  context: CanvasRenderingContext2D,
  background: HTMLCanvasElement,
  furniture: Layer[],
  sprites: Sprites,
  characters: Character[],
  visible: Area,
  before?: Character[],
): void {
  const changed = (before
    ? characters.flatMap((character, index) => {
        const previous = before[index];
        const isSame = previous && JSON.stringify(previous) === JSON.stringify(character);
        return isSame ? [] : [areaOf(character), ...(previous ? [areaOf(previous)] : [])];
      })
    : [visible]
  ).filter((area) => overlap(area, visible));
  if (changed.length === 0) return;
  const layers = [
    ...furniture,
    ...characters.map((character): Layer => ({
      middle: character.middle,
      area: areaOf(character),
      draw: () => drawCharacter(context, sprites.characters[character.outfit], character),
    })),
  ];
  layers.sort((a, b) => a.middle - b.middle);
  for (const area of changed) {
    const { left, top, width, height } = alignToPixels(context, area);
    context.save();
    context.beginPath();
    context.rect(left, top, width, height);
    context.clip();
    context.clearRect(left, top, width, height);
    context.drawImage(background, left, top, width, height, left, top, width, height);
    for (const layer of layers) if (overlap(layer.area, area)) layer.draw(context);
    context.restore();
  }
}

/**
 * The last row of the image is the front corner of the footprint. A long piece is cut in columns,
 * each one as close as the tile it stands on: people may be behind one end and beside the other.
 */
function furnitureLayers(plan: BuildingPlan, sprite: HTMLImageElement, item: Furniture): Layer[] {
  const image = item.isMirrored ? mirror(sprite) : sprite;
  const front = cornerOf(plan, { x: item.x + item.width, y: item.y + item.depth });
  const left = front.x - item.width * HALF;
  const top = front.y - image.height;
  if (SEATS_FROM_THE_FRONT.includes(item.sprite)) {
    const area = { left, top, width: image.width, height: image.height };
    return [{ middle: feetAt(plan, item).y + 0.5, area, draw: (context) => context.drawImage(image, left, top) }];
  }
  const nearer = SEATS_FROM_BEHIND.includes(item.sprite) ? 1.5 : 0;
  return Array.from({ length: item.width + item.depth }, (_, column) => {
    const tile = {
      x: item.x + Math.max(0, Math.min(column - item.depth + 1, item.width - 1)),
      y: item.y + Math.max(0, Math.min(item.depth - column, item.depth - 1)),
    };
    const offset = column * HALF;
    return {
      middle: feetAt(plan, tile).y + nearer,
      area: { left: left + offset, top, width: HALF, height: image.height },
      draw: (context) =>
        context.drawImage(image, offset, 0, HALF, image.height, left + offset, top, HALF, image.height),
    };
  });
}

function mirror(image: HTMLImageElement): HTMLCanvasElement {
  const canvas = document.createElement("canvas");
  Object.assign(canvas, { width: image.width, height: image.height });
  const context = getContext(canvas);
  context.scale(-1, 1);
  context.drawImage(image, -image.width, 0);
  return canvas;
}

function dividerLayer(plan: BuildingPlan, image: HTMLImageElement, { x, y, side }: Divider): Layer {
  const corner = cornerOf(plan, { x, y });
  const frame = side === "left" ? 0 : TILE_WIDTH;
  const top = corner.y + TILE_HEIGHT - image.height;
  return {
    middle: feetAt(plan, side === "left" ? { x: x - 0.5, y } : { x, y: y - 0.5 }).y,
    area: { left: corner.x - HALF, top, width: TILE_WIDTH, height: image.height },
    draw: (context) =>
      context.drawImage(image, frame, 0, TILE_WIDTH, image.height, corner.x - HALF, top, TILE_WIDTH, image.height),
  };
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
