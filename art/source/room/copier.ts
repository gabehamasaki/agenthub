import { PALETTE, RAMPS } from '../_theme';
import { defineFurniture } from './_iso';

/** Against the up-right wall, facing down-left. */
export default defineFurniture(1, 1, 44, (canvas) => {
  const { cream, steel, mask, hoodie } = RAMPS;
  canvas
    .box({ x: 0.1, y: 0.1, z: 0, width: 0.8, depth: 0.62, height: 27 }, cream)
    .box({ x: 0.08, y: 0.08, z: 27, width: 0.84, depth: 0.66, height: 5 }, steel)
    .box({ x: 0.14, y: 0.14, z: 32, width: 0.6, depth: 0.5, height: 3 }, mask);
  for (const z of [8, 16]) canvas.edge([0.12, 0.72, z], [0.88, 0.72, z], PALETTE.ink);
  for (const z of [5, 13]) canvas.edge([0.42, 0.72, z], [0.58, 0.72, z], cream.dark);
  canvas.face([[0.2, 0.72, 19], [0.66, 0.72, 19], [0.66, 0.72, 24], [0.2, 0.72, 24]], mask.dark);
  canvas.face([[0.26, 0.72, 19], [0.6, 0.72, 19], [0.6, 0.94, 18], [0.26, 0.94, 18]], PALETTE.white);
  const [ledX, ledY] = canvas.at(0.8, 0.72, 23);
  canvas.pixels.rect(ledX - 1, ledY - 1, 3, 3, hoodie.lit);
});
