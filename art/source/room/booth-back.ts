import { RAMPS } from '../_theme';
import { defineFurniture } from './_iso';

/** The near bench of the pub, seen from behind. Lower, so that it does not hide the table. */
export default defineFurniture(1, 2, 34, (canvas) => {
  const { brick, brown } = RAMPS;
  canvas
    .box({ x: 0.06, y: 0.06, z: 0, width: 0.66, depth: 1.88, height: 12 }, brick)
    .box({ x: 0.72, y: 0.06, z: 0, width: 0.2, depth: 1.88, height: 26 }, brick)
    .box({ x: 0.7, y: 0.04, z: 26, width: 0.24, depth: 1.92, height: 3 }, brown);
});
