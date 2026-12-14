import { RAMPS } from '../_theme';
import { defineCharacter } from './_character';
import type { Part } from './_parts';
import type { Outfit, View } from './_raccoon';

function drawSuit(part: Part, view: View): void {
  part.inside((pixels) => {
    if (view === 'back') {
      pixels.hSpan(42, 26, 38, RAMPS.cream.lit).vSpan(32, 52, 60, RAMPS.suit.dark);
      return;
    }
    pixels.fillPolygon([[25, 39], [42, 39], [40, 45], [34, 54], [28, 45]], RAMPS.suit.dark);
    pixels.fillPolygon([[28, 39], [40, 39], [38, 45], [34, 51], [30, 45]], RAMPS.cream.base);
    pixels.fillPolygon([[33, 41], [35, 41], [36, 49], [34, 52], [32, 49]], RAMPS.lamp.base);
    pixels.vSpan(34, 54, 60, RAMPS.suit.dark).set(36, 56, RAMPS.lamp.dark);
  });
}

export const SUIT: Outfit = { top: RAMPS.suit, trousers: RAMPS.suit, body: drawSuit };

export default defineCharacter(SUIT);
