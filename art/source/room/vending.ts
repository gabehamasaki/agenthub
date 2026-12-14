import { PALETTE, RAMPS } from '../_theme';
import { defineFurniture } from './_iso';

/** Snacks, against the up-right wall and facing down-left. */
export default defineFurniture(1, 1, 72, (canvas) => {
  const { navy, scarlet, lamp, hoodie, couch, teal, pink, steel } = RAMPS;
  const front = (from: number, to: number, bottom: number, top: number, color: string) =>
    canvas.face([[from, 0.66, bottom], [to, 0.66, bottom], [to, 0.66, top], [from, 0.66, top]], color);
  canvas.box({ x: 0.08, y: 0.06, z: 0, width: 0.84, depth: 0.6, height: 66 }, navy);
  front(0.14, 0.66, 18, 61, PALETTE.ink);
  front(0.17, 0.63, 20, 59, RAMPS.glass.dark);
  const snacks = [scarlet.base, lamp.base, hoodie.base, couch.base, teal.lit, pink.base];
  for (const [row, z] of [21, 31, 41, 51].entries()) {
    front(0.17, 0.63, z - 1, z, steel.lit);
    for (const [column, x] of [0.2, 0.35, 0.5].entries()) {
      front(x, x + 0.1, z, z + 6, snacks[(row * 2 + column) % snacks.length]);
    }
  }
  front(0.72, 0.86, 38, 50, PALETTE.ink);
  front(0.74, 0.84, 44, 48, lamp.lit);
  front(0.2, 0.6, 6, 13, PALETTE.ink);
  front(0.23, 0.57, 7, 12, navy.dark);
});
