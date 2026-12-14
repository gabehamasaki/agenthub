import { useQuery } from "@tanstack/react-query";
import type { FloorSprite, FurnitureSprite, WallSprite } from "../utils/building-plan";

/** One strip for each costume of `art/source/characters/_cast.ts`. */
const OUTFITS = [
  "michael", "dwight", "jim", "pam", "angela", "kevin", "stanley", "rachel", "monica", "phoebe", "joey",
  "chandler", "ross", "ted", "barney", "robin", "lily", "marshall", "jake", "amy", "rosa", "holt", "terry",
  "charles", "gina",
];
const FLOORS: FloorSprite[] = ["floor", "floor-wood", "floor-tile", "floor-carpet"];
const WALLS: WallSprite[] = ["wall", "door", "window", "board"];
const FURNITURE: FurnitureSprite[] = [
  "desk",
  "desk-back",
  "ceo-desk",
  "chair",
  "chair-back",
  "sofa",
  "booth",
  "booth-back",
  "pub-table",
  "coffee-table",
  "cafe-table",
  "meeting-table",
  "reception",
  "copier",
  "plant",
  "bookshelf",
  "counter",
  "fridge",
  "vending",
  "arcade",
  "water-cooler",
];

export interface Sprites {
  characters: Record<string, HTMLImageElement>;
  furniture: Record<FurnitureSprite, HTMLImageElement>;
  floors: Record<FloorSprite, HTMLImageElement>;
  walls: Record<WallSprite, HTMLImageElement>;
  divider: HTMLImageElement;
}

async function loadImage(path: string): Promise<HTMLImageElement> {
  const image = new Image();
  image.src = `/sprites/${path}.png`;
  await image.decode();
  return image;
}

async function loadImages<Name extends string>(folder: string, names: Name[]) {
  const images = await Promise.all(names.map((name) => loadImage(`${folder}/${name}`)));
  return Object.fromEntries(names.map((name, index) => [name, images[index]])) as Record<Name, HTMLImageElement>;
}

async function loadSprites(): Promise<Sprites> {
  const [characters, furniture, floors, walls, divider] = await Promise.all([
    loadImages("characters", OUTFITS),
    loadImages("room", FURNITURE),
    loadImages("room", FLOORS),
    loadImages("room", WALLS),
    loadImage("room/divider"),
  ]);
  return { characters, furniture, floors, walls, divider };
}

export function useSprites() {
  return useQuery({ queryKey: ["sprites"], queryFn: loadSprites, staleTime: Infinity, gcTime: Infinity });
}
