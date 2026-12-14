import { defineAsset } from '@core';
import { PALETTE, RAMPS, type Ramp } from '../_theme';
import { IsoCanvas } from './_iso';

export const WALL_HEIGHT = 96;

/** Corners on the plane of the wall: along the tile edge from 0 to 1, and up in pixels. */
export type Panel = (from: number, to: number, bottom: number, top: number, color: string) => void;

export interface WallSide {
  panel: Panel;
  /** The tone of a ramp that this side gets from the light. */
  tone: (ramp: Ramp) => string;
}

/**
 * One tile of wall. Frame 0 closes the up-left side of the floor, and frame 1 the up-right side.
 * The image is 32 px wide and its last row is the lowest point of the tile edge.
 */
export function defineWall(draw: (side: WallSide) => void) {
  return defineAsset({
    width: 32,
    height: WALL_HEIGHT + 16,
    scale: 1,
    frames: 2,
    animations: { left: [0], right: [1] },
    antialiasing: 'none',
    render({ ctx, frameIndex }) {
      const isLeft = frameIndex === 0;
      const canvas = isLeft ? new IsoCanvas(0, 1, WALL_HEIGHT) : new IsoCanvas(1, 0, WALL_HEIGHT);
      const at = (along: number, z: number): [number, number, number] =>
        isLeft ? [0, along, z] : [along, 0, z];
      const panel: Panel = (from, to, bottom, top, color) =>
        canvas.face([at(from, bottom), at(to, bottom), at(to, top), at(from, top)], color);
      const tone = (ramp: Ramp) => (isLeft ? ramp.dark : ramp.base);
      panel(0, 1, 0, WALL_HEIGHT, tone(RAMPS.wall));
      panel(0, 1, 0, 7, tone(RAMPS.wood));
      panel(0, 1, 7, 8, PALETTE.ink);
      panel(0, 1, WALL_HEIGHT - 4, WALL_HEIGHT, RAMPS.wall.lit);
      panel(0, 1, WALL_HEIGHT - 5, WALL_HEIGHT - 4, RAMPS.wood.dark);
      draw({ panel, tone });
      canvas.pixels.render(ctx);
    },
  });
}
