import { PALETTE, RAMPS } from '../_theme';
import { defineWall } from './_wall';

/** The city outside, with the light coming from the top left. */
export default defineWall(({ panel, tone }) => {
  const { wood, glass, floor } = RAMPS;
  panel(0.1, 0.9, 32, 82, PALETTE.ink);
  panel(0.13, 0.87, 34, 80, tone(wood));
  panel(0.2, 0.8, 38, 77, glass.base);
  panel(0.2, 0.8, 60, 77, glass.lit);
  panel(0.22, 0.36, 38, 54, floor.lit);
  panel(0.36, 0.5, 38, 64, floor.base);
  panel(0.58, 0.76, 38, 58, floor.lit);
  panel(0.48, 0.52, 38, 77, tone(wood));
  panel(0.06, 0.94, 29, 34, PALETTE.ink);
  panel(0.08, 0.92, 30, 33, wood.lit);
});
