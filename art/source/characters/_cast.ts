import { PALETTE, RAMPS } from '../_theme';
import type { Outfit } from './_raccoon';
import {
  apron, badge, belt, buttons, captainCap, chefHat, collar, flowers, glasses, goatee, hair, lapels, layers,
  moustache, neck, necklace, open, plaid, scarf, stripes, suspenders, tie, uniform, vest,
} from './_wardrobe';

const {
  auburn, blond, brick, brown, cream, denim, ginger, hoodie, khaki, lamp, leather, mask, mustard, navy, pink, raven, scarlet,
  sky, slate, steel, suit, teal, wood,
} = RAMPS;

/** Raccoons dressed as a nod to the people of the sitcoms. Each file name is the one of its character. */
export const CAST = {
  // The Office
  michael: { top: slate, trousers: slate, body: layers(lapels(slate, cream.lit), tie(scarlet)), ...hair('parted', raven) },
  dwight: {
    top: mustard, trousers: brown, body: layers(collar(mustard.lit), tie(brown), belt),
    ...hair('parted', brown), headwear: layers(hair('parted', brown).headwear!, glasses(raven.dark)),
  },
  jim: { top: sky, trousers: slate, body: layers(collar(PALETTE.white), tie(navy, true), belt), ...hair('short', brown) },
  pam: { top: pink, trousers: slate, body: layers(open(pink, cream.lit), buttons(pink.dark)), ...hair('curly', auburn) },
  angela: { top: cream, trousers: steel, body: layers(collar(cream.dark), necklace(lamp.dark)), ...hair('bun', blond) },
  kevin: { top: khaki, trousers: brown, body: layers(collar(khaki.lit), tie(brick), belt), headwear: goatee(brown) },
  stanley: {
    top: cream, trousers: brown, body: layers(vest(brown), neck(cream.lit), tie(mustard)),
    headwear: layers(moustache(steel), glasses(lamp.dark)),
  },
  // Friends
  rachel: { top: cream, trousers: raven, body: apron(hoodie), ...hair('long', blond) },
  monica: { top: cream, trousers: slate, body: buttons(mask.base), ...hair('long', raven), headwear: layers(hair('long', raven).headwear!, chefHat) },
  phoebe: { top: suit, trousers: teal, body: layers(stripes(pink.base), necklace(lamp.base)), ...hair('long', blond), headwear: layers(hair('long', blond).headwear!, flowers) },
  joey: { top: leather, trousers: denim, body: open(leather, scarlet.base), ...hair('spiky', raven) },
  chandler: { top: sky, trousers: khaki, body: layers(vest(teal), neck(PALETTE.white), tie(suit)), ...hair('parted', brown) },
  ross: { top: brown, trousers: khaki, body: lapels(brown, suit.base), ...hair('spiky', raven) },
  // How I Met Your Mother
  ted: { top: khaki, trousers: denim, body: layers(lapels(khaki, hoodie.base)), ...hair('short', raven) },
  barney: { top: raven, trousers: raven, body: layers(lapels(raven, PALETTE.white), tie(steel)), ...hair('spiky', blond) },
  robin: { top: scarlet, trousers: raven, body: layers(open(scarlet, cream.lit), scarf(steel)), ...hair('long', brown) },
  lily: { top: teal, trousers: suit, body: layers(stripes(cream.base), necklace(scarlet.base)), ...hair('bangs', ginger) },
  marshall: { top: cream, trousers: denim, body: layers(stripes(hoodie.base), collar(hoodie.dark)), ...hair('short', brown) },
  // Brooklyn Nine-Nine
  jake: { top: denim, trousers: denim, body: layers(plaid(navy.base, sky.base), open(denim, steel.lit), badge), ...hair('short', brown) },
  amy: { top: navy, trousers: navy, body: layers(lapels(navy, sky.lit), badge), ...hair('long', raven) },
  rosa: { top: leather, trousers: raven, body: layers(open(leather, raven.lit), badge), ...hair('curly', raven) },
  holt: { top: navy, trousers: navy, body: layers(collar(navy.lit), tie(raven), uniform), headwear: captainCap },
  terry: { top: sky, trousers: slate, body: layers(collar(PALETTE.white), suspenders(scarlet.dark), tie(scarlet), belt), headwear: goatee(raven) },
  charles: { top: wood, trousers: khaki, body: layers(lapels(wood, cream.base), tie(teal)), ...hair('short', raven) },
  gina: { top: scarlet, trousers: leather, body: layers(plaid(lamp.base, teal.lit), scarf(suit)), ...hair('long', ginger) },
} satisfies Record<string, Outfit>;
