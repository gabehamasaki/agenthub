import type { PixelCanvas } from '@core/pixel';
import { RAMPS } from '../_theme';
import { defineCharacter } from './_character';
import { Part, type Point } from './_parts';
import type { Outfit, View } from './_raccoon';

function drawLabCoat(part: Part, view: View): void {
  part.inside((pixels) => {
    if (view === 'back') {
      pixels.hSpan(54, 28, 37, RAMPS.cream.dark).vSpan(32, 57, 66, RAMPS.cream.dark);
      return;
    }
    pixels.fillPolygon([[27, 39], [41, 39], [34, 50]], RAMPS.glass.dark);
    pixels.line(28, 42, 34, 51, RAMPS.cream.dark).line(40, 42, 34, 51, RAMPS.cream.dark);
    pixels.vSpan(34, 51, 66, RAMPS.cream.dark);
    pixels.set(36, 54, RAMPS.mask.lit).set(36, 58, RAMPS.mask.lit);
    pixels.hSpan(57, 27, 31, RAMPS.cream.dark);
  });
}

function octagon([x, y]: Point, radius: number): Point[] {
  const side = Math.floor(radius / 2);
  return [[x - side, y - radius], [x + side, y - radius], [x + radius, y - side], [x + radius, y + side],
    [x + side, y + radius], [x - side, y + radius], [x - radius, y + side], [x - radius, y - side]];
}

function drawMagnifier(target: PixelCanvas, [x, y]: Point, drop: number): void {
  const lens: Point = [x + 7, y - 9];
  new Part()
    .tube([[x, y], [lens[0] - 2, lens[1] + 4]], () => 0, () => RAMPS.lamp)
    .stamp(target, 0, drop);
  new Part()
    .shape(octagon(lens, 5), RAMPS.lamp)
    .stamp(target, 0, drop, (pixels) => {
      pixels.fillPolygon(octagon(lens, 3), RAMPS.glass.base);
      pixels.line(lens[0] - 2, lens[1], lens[0], lens[1] - 2, RAMPS.glass.lit);
    });
}

export const LAB_COAT: Outfit = {
  top: RAMPS.cream,
  trousers: RAMPS.denim,
  coatLength: 6,
  body: drawLabCoat,
  held: drawMagnifier,
};

export default defineCharacter(LAB_COAT);
