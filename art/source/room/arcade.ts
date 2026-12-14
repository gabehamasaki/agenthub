import { PALETTE, RAMPS } from '../_theme';
import { defineFurniture } from './_iso';

/** Against the up-right wall, facing down-left. */
export default defineFurniture(1, 1, 70, (canvas) => {
  const { scarlet, suit, mask, lamp, hoodie, teal } = RAMPS;
  const screen = (from: number, to: number, bottom: number, top: number, color: string) =>
    canvas.face([[from, 0.5, bottom], [to, 0.5, bottom], [to, 0.5, top], [from, 0.5, top]], color);
  canvas
    .box({ x: 0.14, y: 0.06, z: 0, width: 0.72, depth: 0.44, height: 66 }, suit)
    .box({ x: 0.14, y: 0.5, z: 0, width: 0.72, depth: 0.22, height: 25 }, suit);
  screen(0.2, 0.8, 55, 63, PALETTE.ink);
  screen(0.23, 0.77, 56, 62, lamp.base);
  screen(0.2, 0.8, 31, 52, PALETTE.ink);
  screen(0.24, 0.76, 33, 50, mask.dark);
  for (const [x, z, color] of [[0.32, 46, hoodie.lit], [0.46, 46, hoodie.lit], [0.6, 46, hoodie.lit], [0.4, 41, teal.lit], [0.54, 41, teal.lit], [0.46, 35, lamp.lit]] as const) {
    screen(x, x + 0.08, z, z + 3, color);
  }
  canvas.box({ x: 0.14, y: 0.48, z: 25, width: 0.72, depth: 0.26, height: 3 }, scarlet);
  const [stickX, stickY] = canvas.at(0.32, 0.6, 28);
  canvas.pixels.rect(stickX - 1, stickY - 6, 2, 6, PALETTE.ink).rect(stickX - 2, stickY - 8, 4, 4, lamp.base);
  const [buttonX, buttonY] = canvas.at(0.6, 0.6, 28);
  canvas.pixels.rect(buttonX - 2, buttonY - 1, 3, 2, hoodie.lit).rect(buttonX + 3, buttonY + 1, 3, 2, lamp.lit);
});
