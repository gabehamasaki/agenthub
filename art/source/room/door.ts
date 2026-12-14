import { PALETTE, RAMPS } from '../_theme';
import { defineWall } from './_wall';

export default defineWall(({ panel, tone }) => {
  const { wood, glass, lamp } = RAMPS;
  panel(0.04, 0.96, 0, 80, PALETTE.ink);
  panel(0.08, 0.92, 0, 78, wood.lit);
  panel(0.16, 0.84, 0, 74, PALETTE.ink);
  panel(0.2, 0.8, 0, 72, tone(wood));
  panel(0.3, 0.7, 40, 64, PALETTE.ink);
  panel(0.34, 0.66, 42, 62, tone(glass));
  panel(0.3, 0.7, 8, 30, PALETTE.ink);
  panel(0.34, 0.66, 10, 28, tone(wood));
  panel(0.68, 0.76, 33, 36, lamp.base);
});
