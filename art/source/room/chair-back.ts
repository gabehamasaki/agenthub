import { RAMPS } from '../_theme';
import { defineFurniture } from './_iso';
import { drawChair } from './_seat';

/** Facing up-right. */
export default defineFurniture(1, 1, 36, (canvas) => drawChair(canvas, RAMPS.slate, true));
