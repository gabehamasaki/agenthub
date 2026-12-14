import { PALETTE, RAMPS } from '../_theme';
import { defineFurniture } from './_iso';

export default defineFurniture(1, 1, 50, (canvas) => {
  const { cream, glass, scarlet, teal } = RAMPS;
  canvas
    .box({ x: 0.3, y: 0.24, z: 0, width: 0.42, depth: 0.42, height: 26 }, cream)
    .box({ x: 0.36, y: 0.3, z: 26, width: 0.3, depth: 0.3, height: 16 }, glass);
  for (const [x, color] of [[0.42, scarlet.base], [0.58, teal.base]] as const) {
    const [left, top] = canvas.at(x, 0.66, 20);
    canvas.pixels.rect(left - 2, top - 1, 4, 4, PALETTE.ink).rect(left - 1, top, 2, 2, color);
  }
});
