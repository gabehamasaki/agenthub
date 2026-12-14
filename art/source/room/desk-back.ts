import { PALETTE, RAMPS } from '../_theme';
import { drawMug, drawPapers } from './desk';
import { defineFurniture } from './_iso';

const TOP = 20;

/** The desk across from the common one: whoever works sits down-right of it, with the screen in sight. */
export default defineFurniture(1, 2, 44, (canvas) => {
  const { laminate, wood, steel, teal, mask, glass, lamp, cream } = RAMPS;
  canvas
    .box({ x: 0.18, y: 0.1, z: 0, width: 0.66, depth: 0.5, height: 17 }, laminate)
    .box({ x: 0.22, y: 0.6, z: 5, width: 0.1, depth: 0.82, height: 12 }, laminate)
    .box({ x: 0.18, y: 1.42, z: 0, width: 0.66, depth: 0.48, height: 17 }, laminate);
  for (const z of [5, 11]) canvas.edge([0.84, 1.46, z], [0.84, 1.88, z], PALETTE.ink);
  canvas.box({ x: 0.06, y: 0.03, z: 17, width: 0.88, depth: 1.94, height: 3 }, wood);
  canvas
    .box({ x: 0.3, y: 0.56, z: TOP, width: 0.22, depth: 0.28, height: 2 }, steel)
    .box({ x: 0.34, y: 0.42, z: TOP + 3, width: 0.12, depth: 0.56, height: 15 }, steel);
  const screen = (inset: number, bottom: number, top: number, color: string) =>
    canvas.face(
      [[0.46, 0.46 + inset, TOP + bottom], [0.46, 0.94 - inset, TOP + bottom], [0.46, 0.94 - inset, TOP + top], [0.46, 0.46 + inset, TOP + top]],
      color,
    );
  screen(0, 5, 16, PALETTE.ink);
  screen(0.04, 6, 15, glass.dark);
  for (const [z, to, color] of [[13, 0.8, glass.lit], [11, 0.68, lamp.lit], [9, 0.74, glass.lit]] as const) {
    canvas.edge([0.46, 0.56, TOP + z], [0.46, to, TOP + z], color);
  }
  canvas
    .face([[0.64, 0.42, TOP], [0.84, 0.42, TOP], [0.84, 0.98, TOP], [0.64, 0.98, TOP]], PALETTE.ink)
    .face([[0.67, 0.46, TOP + 1], [0.82, 0.46, TOP + 1], [0.82, 0.94, TOP + 1], [0.67, 0.94, TOP + 1]], steel.lit)
    .box({ x: 0.2, y: 1.2, z: TOP, width: 0.24, depth: 0.28, height: 3 }, mask);
  drawPapers(canvas, 0.58, 1.14, TOP);
  canvas.box({ x: 0.2, y: 1.58, z: TOP, width: 0.26, depth: 0.3, height: 5 }, cream);
  drawMug(canvas, 0.74, 1.72, TOP, teal.base);
});
