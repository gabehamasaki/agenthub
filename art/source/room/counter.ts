import { PALETTE, RAMPS } from '../_theme';
import { defineFurniture } from './_iso';

/** The coffee machine and the sink, against the up-right wall and facing down-left. */
export default defineFurniture(2, 1, 52, (canvas) => {
  const { teal, cream, steel, scarlet, mask, lamp } = RAMPS;
  canvas
    .box({ x: 0.04, y: 0.06, z: 0, width: 1.92, depth: 0.6, height: 21 }, teal)
    .box({ x: 0, y: 0.04, z: 21, width: 2, depth: 0.68, height: 3 }, cream);
  for (const x of [0.5, 0.98, 1.46]) canvas.edge([x, 0.66, 1], [x, 0.66, 19], teal.dark);
  for (const x of [0.4, 0.6, 1.36, 1.56]) canvas.edge([x, 0.66, 13], [x, 0.66, 16], cream.lit);
  canvas
    .box({ x: 0.2, y: 0.12, z: 24, width: 0.52, depth: 0.4, height: 22 }, scarlet)
    .face([[0.28, 0.52, 26], [0.64, 0.52, 26], [0.64, 0.52, 37], [0.28, 0.52, 37]], mask.dark)
    .face([[0.3, 0.52, 40], [0.4, 0.52, 40], [0.4, 0.52, 43], [0.3, 0.52, 43]], lamp.base);
  const [cupX, cupY] = canvas.at(0.46, 0.54, 26);
  canvas.pixels.rect(cupX - 2, cupY - 4, 5, 5, cream.lit).hSpan(cupY - 4, cupX - 2, cupX + 2, RAMPS.wood.dark);
  canvas
    .face([[1.1, 0.18, 24], [1.6, 0.18, 24], [1.6, 0.54, 24], [1.1, 0.54, 24]], PALETTE.ink)
    .face([[1.14, 0.22, 24], [1.56, 0.22, 24], [1.56, 0.5, 24], [1.14, 0.5, 24]], steel.dark);
  const [tapX, tapY] = canvas.at(1.34, 0.16, 24);
  canvas.pixels.rect(tapX - 1, tapY - 11, 3, 11, PALETTE.ink).rect(tapX - 4, tapY - 11, 6, 3, PALETTE.ink);
  canvas.pixels.vSpan(tapX, tapY - 10, tapY - 1, steel.lit).hSpan(tapY - 10, tapX - 3, tapX, steel.lit);
});
