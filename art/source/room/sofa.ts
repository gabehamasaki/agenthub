import { RAMPS } from '../_theme';
import { defineFurniture } from './_iso';

/** Two seats, facing down-right. */
export default defineFurniture(1, 2, 34, (canvas) => {
  const { teal, wood } = RAMPS;
  for (const [x, y] of [[0.1, 0.12], [0.1, 1.78], [0.78, 1.78], [0.78, 0.12]]) {
    canvas.box({ x, y, z: 0, width: 0.1, depth: 0.1, height: 4 }, wood);
  }
  canvas
    .box({ x: 0.06, y: 0.06, z: 4, width: 0.26, depth: 1.88, height: 28 }, teal)
    .box({ x: 0.1, y: 0.06, z: 4, width: 0.8, depth: 0.2, height: 17 }, teal)
    .box({ x: 0.32, y: 0.26, z: 4, width: 0.56, depth: 0.74, height: 11 }, teal)
    .box({ x: 0.32, y: 1, z: 4, width: 0.56, depth: 0.74, height: 11 }, teal)
    .box({ x: 0.1, y: 1.74, z: 4, width: 0.8, depth: 0.2, height: 17 }, teal);
});
