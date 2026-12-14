import type { PixelCanvas } from '@core/pixel';
import { RAMPS } from '../_theme';
import { defineCharacter } from './_character';
import { Part } from './_parts';
import type { Outfit, View } from './_raccoon';

function drawHoodie(part: Part, view: View): void {
  part.inside((pixels) => {
    if (view === 'back') {
      pixels.fillPolygon([[24, 39], [40, 39], [38, 47], [32, 50], [26, 47]], RAMPS.hoodie.dark);
      return;
    }
    pixels.fillPolygon([[25, 39], [41, 39], [38, 44], [34, 46], [28, 44]], RAMPS.hoodie.dark);
    pixels.vSpan(31, 45, 49, RAMPS.cream.lit).vSpan(36, 45, 48, RAMPS.cream.lit);
    pixels.line(28, 57, 30, 52, RAMPS.hoodie.dark).line(39, 57, 37, 52, RAMPS.hoodie.dark);
    pixels.hSpan(52, 30, 37, RAMPS.hoodie.dark);
  });
}

export function drawHeadphones(target: PixelCanvas, drop: number, view: View): void {
  new Part()
    .tube([[17, 26], [18, 10], [45, 10], [47, 26]], () => 0, () => RAMPS.lamp)
    .stamp(target, 0, drop);
  const cup = (x: number) =>
    new Part()
      .shape([[x, 24], [x + 4, 24], [x + 5, 26], [x + 5, 32], [x + 4, 34], [x, 34], [x - 1, 32], [x - 1, 26]], RAMPS.lamp)
      .stamp(target, 0, drop);
  cup(14);
  if (view === 'back') {
    cup(45);
    return;
  }
  new Part().shape([[48, 26], [49, 26], [49, 32], [48, 32]], RAMPS.lamp).stamp(target, 0, drop);
}

export const HOODIE: Outfit = {
  top: RAMPS.hoodie,
  trousers: RAMPS.denim,
  body: drawHoodie,
  headwear: drawHeadphones,
};

export default defineCharacter(HOODIE);
