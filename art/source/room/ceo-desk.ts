import { PALETTE, RAMPS } from '../_theme';
import { drawMonitor, drawMug, drawPapers } from './desk';
import { defineFurniture } from './_iso';

const TOP = 22;

/** Heavier than the common desk, closed in front, with a trophy and the boss's mug. */
export default defineFurniture(1, 2, 48, (canvas) => {
  const { brown, wood, steel, lamp, cream } = RAMPS;
  canvas
    .box({ x: 0.14, y: 0.08, z: 0, width: 0.7, depth: 1.84, height: 19 }, brown)
    .box({ x: 0.04, y: 0.02, z: 19, width: 0.92, depth: 1.96, height: 3 }, wood);
  for (const [from, to] of [[0.2, 0.92], [1.06, 1.78]]) {
    canvas
      .edge([0.84, from, 4], [0.84, to, 4], brown.lit)
      .edge([0.84, from, 15], [0.84, to, 15], brown.lit)
      .edge([0.84, from, 4], [0.84, from, 15], brown.lit)
      .edge([0.84, to, 4], [0.84, to, 15], brown.lit);
  }
  canvas
    .face([[0.14, 0.36, TOP], [0.34, 0.36, TOP], [0.34, 0.92, TOP], [0.14, 0.92, TOP]], PALETTE.ink)
    .face([[0.17, 0.4, TOP + 1], [0.32, 0.4, TOP + 1], [0.32, 0.88, TOP + 1], [0.17, 0.88, TOP + 1]], steel.lit);
  // Trophy.
  canvas.box({ x: 0.6, y: 0.14, z: TOP, width: 0.16, depth: 0.16, height: 3 }, brown);
  const [cupX, cupY] = canvas.at(0.68, 0.22, TOP + 3);
  canvas.pixels
    .rect(cupX - 4, cupY - 10, 9, 7, PALETTE.ink)
    .rect(cupX - 1, cupY - 4, 3, 5, PALETTE.ink)
    .rect(cupX - 3, cupY - 9, 7, 5, lamp.base)
    .vSpan(cupX - 2, cupY - 9, cupY - 6, lamp.lit)
    .vSpan(cupX, cupY - 4, cupY, lamp.dark);
  drawMonitor(canvas, 0.5, 0.98, TOP);
  drawPapers(canvas, 0.24, 1.18, TOP);
  drawMug(canvas, 0.4, 1.78, TOP, cream.lit);
});
