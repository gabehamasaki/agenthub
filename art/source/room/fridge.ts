import { PALETTE, RAMPS } from '../_theme';
import { defineFurniture } from './_iso';

/** Against the up-right wall, facing down-left. */
export default defineFurniture(1, 1, 62, (canvas) => {
  const { steel, lamp, scarlet, hoodie } = RAMPS;
  canvas
    .box({ x: 0.1, y: 0.06, z: 0, width: 0.8, depth: 0.62, height: 58 }, steel)
    .edge([0.1, 0.68, 36], [0.9, 0.68, 36], PALETTE.ink)
    .edge([0.8, 0.68, 40], [0.8, 0.68, 48], PALETTE.ink)
    .edge([0.8, 0.68, 22], [0.8, 0.68, 32], PALETTE.ink);
  for (const [x, z, color] of [[0.26, 46, lamp.base], [0.46, 50, scarlet.base], [0.4, 42, hoodie.base]] as const) {
    const [left, top] = canvas.at(x, 0.68, z);
    canvas.pixels.rect(left, top, 4, 4, color);
  }
});
