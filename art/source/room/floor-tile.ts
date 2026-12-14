import { RAMPS } from '../_theme';
import { defineFloor } from './_floor';

const { lit, dark } = RAMPS.cream;

/** Four small tiles, two of each tone. */
export default defineFloor({ ...RAMPS.cream, lit: dark }, (pixels) => {
  for (let y = 1; y < 15; y++) {
    const half = 2 * Math.min(y, 15 - y) + 1;
    pixels.hSpan(y, 32 - half, 31 + half, lit).hSpan(y + 16, 32 - half, 31 + half, lit);
  }
});
