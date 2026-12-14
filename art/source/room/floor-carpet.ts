import { RAMPS } from '../_theme';
import { defineFloor } from './_floor';

const { base, lit, dark } = RAMPS.carpet;

/** Without visible tile edges, so that a room reads as one piece of cloth. */
export default defineFloor({ lit: base, base, dark: base }, (pixels) => {
  for (const [x, y] of [[32, 6], [20, 12], [44, 12], [32, 18], [12, 16], [52, 17], [22, 23], [42, 23], [32, 27]]) {
    pixels.hSpan(y, x, x + 1, lit).hSpan(y + 1, x + 1, x + 2, dark);
  }
});
