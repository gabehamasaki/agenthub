import { defineAsset } from '@core';
import { RAMPS } from '../_theme';
import { IsoCanvas } from './_iso';

const HEIGHT = 24;
const THICKNESS = 0.12;

/**
 * A low wall on one edge of a tile, so that whoever is behind it stays in sight. Frame 0 follows
 * the down-left direction and frame 1 the down-right one. The image covers a whole tile, with the
 * edge on its up-left or up-right side.
 */
export default defineAsset({
  width: 64,
  height: HEIGHT + 32,
  scale: 1,
  frames: 2,
  animations: { left: [0], right: [1] },
  antialiasing: 'none',
  render({ ctx, frameIndex }) {
    const canvas = new IsoCanvas(1, 1, HEIGHT);
    const size = frameIndex === 0 ? { width: THICKNESS, depth: 1 } : { width: 1, depth: THICKNESS };
    canvas
      .box({ x: 0, y: 0, z: 0, ...size, height: HEIGHT - 5 }, RAMPS.wall)
      .box({ x: 0, y: 0, z: HEIGHT - 5, ...size, height: 3 }, RAMPS.wood);
    canvas.pixels.render(ctx);
  },
});
