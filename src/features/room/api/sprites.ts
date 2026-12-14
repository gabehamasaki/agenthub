import { useQuery } from "@tanstack/react-query";
import type { CharacterOutfit } from "../types/room-member";
import type { Furniture } from "../utils/room-plan";

export interface Sprites {
  characters: Record<CharacterOutfit, HTMLImageElement>;
  furniture: Record<Furniture["sprite"], HTMLImageElement>;
  floor: HTMLImageElement;
  wall: HTMLImageElement;
  door: HTMLImageElement;
}

async function loadImage(path: string): Promise<HTMLImageElement> {
  const image = new Image();
  image.src = `/sprites/${path}.png`;
  await image.decode();
  return image;
}

async function loadSprites(): Promise<Sprites> {
  const [leader, dev, qa, designer, desk, sofa, plant, floor, wall, door] = await Promise.all(
    [
      "characters/leader",
      "characters/dev",
      "characters/qa",
      "characters/designer",
      "room/desk",
      "room/sofa",
      "room/plant",
      "room/floor",
      "room/wall",
      "room/door",
    ].map(loadImage),
  );
  return {
    characters: { leader, dev, qa, designer },
    furniture: { desk, sofa, plant },
    floor,
    wall,
    door,
  };
}

export function useSprites() {
  return useQuery({ queryKey: ["sprites"], queryFn: loadSprites, staleTime: Infinity, gcTime: Infinity });
}
