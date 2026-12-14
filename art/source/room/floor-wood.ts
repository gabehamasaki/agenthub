import { RAMPS } from '../_theme';
import { defineFloor } from './_floor';

const { lit, dark } = RAMPS.parquet;

/** Planks along the down-right direction, with their ends apart. */
export default defineFloor(RAMPS.parquet, (pixels) => {
  for (const along of [8, 16, 24]) pixels.line(32 - along * 2 + 1, along, 63 - along * 2 - 1, along + 15, dark);
  pixels.line(38, 11, 34, 13, dark).line(22, 19, 18, 21, dark).line(44, 14, 48, 16, lit).line(24, 24, 28, 26, lit);
});
