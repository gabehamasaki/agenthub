import { PALETTE, RAMPS } from '../_theme';
import { drawMug, drawPapers } from './desk';
import { defineFurniture } from './_iso';

const TOP = 21;

/** For eight people, with chairs all around. */
export default defineFurniture(3, 2, 40, (canvas) => {
  const { wood, brown, scarlet, lamp, teal, steel, mask } = RAMPS;
  canvas
    .box({ x: 0.5, y: 0.7, z: 0, width: 0.4, depth: 0.6, height: 17 }, brown)
    .box({ x: 2.1, y: 0.7, z: 0, width: 0.4, depth: 0.6, height: 17 }, brown)
    .box({ x: 0.06, y: 0.14, z: 17, width: 2.88, depth: 1.72, height: 4 }, wood);
  canvas
    .edge([0.3, 0.42, TOP], [2.7, 0.42, TOP], wood.base)
    .edge([0.3, 1.58, TOP], [2.7, 1.58, TOP], wood.base)
    .edge([0.3, 0.42, TOP], [0.3, 1.58, TOP], wood.base)
    .edge([2.7, 0.42, TOP], [2.7, 1.58, TOP], wood.base);
  for (const [x, y] of [[0.4, 0.26], [2.2, 0.26], [0.5, 1.4], [1.4, 1.42], [2.3, 1.36]]) drawPapers(canvas, x, y, TOP);
  // The phone for calls with the other branches.
  canvas.box({ x: 1.36, y: 0.84, z: TOP, width: 0.34, depth: 0.34, height: 3 }, mask);
  const [ledX, ledY] = canvas.at(1.53, 1, TOP + 3);
  canvas.pixels.rect(ledX - 1, ledY, 2, 1, RAMPS.hoodie.lit);
  canvas
    .box({ x: 1.3, y: 0.28, z: TOP, width: 0.4, depth: 0.28, height: 1 }, steel)
    .face([[1.3, 0.56, TOP + 1], [1.7, 0.56, TOP + 1], [1.7, 0.56, TOP + 10], [1.3, 0.56, TOP + 10]], PALETTE.ink)
    .face([[1.33, 0.56, TOP + 2], [1.67, 0.56, TOP + 2], [1.67, 0.56, TOP + 9], [1.33, 0.56, TOP + 9]], steel.base);
  drawMug(canvas, 0.92, 0.5, TOP, scarlet.base);
  drawMug(canvas, 2.02, 1.64, TOP, lamp.base);
  drawMug(canvas, 2.76, 0.7, TOP, teal.base);
});
