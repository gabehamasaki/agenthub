import { RAMPS } from '../_theme';
import { drawMonitor, drawPapers } from './desk';
import { defineFurniture } from './_iso';

/** A desk with a higher counter in front, facing down-left. */
export default defineFurniture(3, 1, 46, (canvas) => {
  const { laminate, wood, steel, hoodie, scarlet, lamp } = RAMPS;
  canvas.box({ x: 0.1, y: 0.08, z: 0, width: 2.8, depth: 0.5, height: 18 }, laminate);
  drawPapers(canvas, 2.3, 0.14, 18);
  drawMonitor(canvas, 1.1, 0.04, 18);
  canvas
    .box({ x: 0.06, y: 0.58, z: 0, width: 2.88, depth: 0.2, height: 25 }, laminate)
    .box({ x: 0.02, y: 0.5, z: 25, width: 2.96, depth: 0.38, height: 3 }, wood);
  for (const x of [0.78, 1.5, 2.22]) canvas.edge([x, 0.78, 2], [x, 0.78, 23], laminate.dark);
  canvas.edge([0.1, 0.78, 4], [2.9, 0.78, 4], laminate.dark);
  // Business cards, and the candy that everyone stops by for.
  canvas.box({ x: 0.4, y: 0.58, z: 28, width: 0.2, depth: 0.18, height: 2 }, steel);
  const [jarX, jarY] = canvas.at(2.4, 0.68, 28);
  canvas.pixels
    .rect(jarX - 5, jarY - 10, 10, 11, RAMPS.mask.dark)
    .rect(jarX - 4, jarY - 9, 8, 9, RAMPS.glass.lit);
  for (const [dx, dy, color] of [[-3, -3, scarlet.base], [0, -3, lamp.base], [-2, -5, hoodie.base], [1, -5, scarlet.lit], [-1, -2, lamp.lit]] as const) {
    canvas.pixels.rect(jarX + dx, jarY + dy, 2, 2, color);
  }
});
