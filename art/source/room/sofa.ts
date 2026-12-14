import { RAMPS } from '../_theme';
import { defineFurniture } from './_iso';
import { drawSofa } from './_seat';

/** The orange couch of the coffee shop. */
export default defineFurniture(1, 2, 36, (canvas) => drawSofa(canvas, { cloth: RAMPS.couch, backHeight: 29 }));
