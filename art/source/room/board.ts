import { PALETTE, RAMPS } from '../_theme';
import { defineWall } from './_wall';

/** A whiteboard with the plan of the week. */
export default defineWall(({ panel, tone }) => {
  const { steel, cream, scarlet, hoodie, lamp, suit } = RAMPS;
  panel(0.04, 0.96, 30, 80, PALETTE.ink);
  panel(0.07, 0.93, 32, 78, tone(steel));
  panel(0.12, 0.88, 36, 75, cream.lit);
  panel(0.18, 0.5, 68, 70, suit.base);
  for (const [from, bottom, color] of [
    [0.18, 54, lamp.base],
    [0.18, 42, hoodie.lit],
    [0.42, 54, scarlet.lit],
    [0.66, 54, lamp.base],
    [0.66, 42, hoodie.lit],
  ] as const) {
    panel(from, from + 0.16, bottom, bottom + 8, color);
  }
});
