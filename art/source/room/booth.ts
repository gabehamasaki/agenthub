import { RAMPS } from '../_theme';
import { defineFurniture } from './_iso';
import { drawSofa } from './_seat';

/** The far bench of the pub. */
export default defineFurniture(1, 2, 46, (canvas) =>
  drawSofa(canvas, { cloth: RAMPS.brick, backHeight: 40, isBench: true }),
);
