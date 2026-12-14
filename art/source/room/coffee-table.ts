import { RAMPS } from '../_theme';
import { drawMug } from './desk';
import { defineFurniture } from './_iso';

/** Low, for the couch of the coffee shop. */
export default defineFurniture(1, 2, 24, (canvas) => {
  const { brown, wood, cream, teal, scarlet } = RAMPS;
  for (const [x, y] of [[0.2, 0.16], [0.72, 0.16], [0.2, 1.74], [0.72, 1.74]]) {
    canvas.box({ x, y, z: 0, width: 0.1, depth: 0.1, height: 10 }, brown);
  }
  canvas.box({ x: 0.14, y: 0.1, z: 10, width: 0.74, depth: 1.8, height: 3 }, wood);
  drawMug(canvas, 0.5, 0.5, 13, cream.lit);
  canvas
    .box({ x: 0.32, y: 0.86, z: 13, width: 0.4, depth: 0.3, height: 2 }, scarlet)
    .box({ x: 0.36, y: 0.86, z: 15, width: 0.34, depth: 0.26, height: 2 }, teal);
  drawMug(canvas, 0.44, 1.56, 13, teal.base);
});
