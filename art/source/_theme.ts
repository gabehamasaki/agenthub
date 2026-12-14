/** Each body part is painted with the `base` of a ramp; shading swaps it for `lit` or `dark`. */
export interface Ramp {
  lit: string;
  base: string;
  dark: string;
}

export const PALETTE = {
  ink: '#1b2136',
  white: '#f8f9fb',
};

export const RAMPS = {
  fur: { lit: '#b9c0d0', base: '#8f98ae', dark: '#697189' },
  mask: { lit: '#4b506b', base: '#363a52', dark: '#282b40' },
  cream: { lit: '#f8f9fb', base: '#e4e6ec', dark: '#bcc2d0' },
  hoodie: { lit: '#63c79a', base: '#3b9c77', dark: '#27705c' },
  denim: { lit: '#6a72a8', base: '#4c5386', dark: '#383d68' },
  suit: { lit: '#786a86', base: '#54465f', dark: '#3b3045' },
  scarlet: { lit: '#e88a9d', base: '#c9556f', dark: '#963a56' },
  khaki: { lit: '#d8c79a', base: '#ab9767', dark: '#7c6b48' },
  glass: { lit: '#def3f6', base: '#a5d2dc', dark: '#6b9fae' },
  lamp: { lit: '#ffe08f', base: '#ffc94a', dark: '#d99a1f' },
  floor: { lit: '#6f83b5', base: '#62759f', dark: '#54668f' },
  wall: { lit: '#f1e3cb', base: '#e0cdb0', dark: '#c4ad8f' },
  wood: { lit: '#c99a6b', base: '#a67549', dark: '#7b5236' },
  steel: { lit: '#dfe3ea', base: '#b4bccb', dark: '#858fa5' },
  leaf: { lit: '#86c779', base: '#4f9b5c', dark: '#33704d' },
  teal: { lit: '#74c5bd', base: '#459a98', dark: '#2f7079' },
} satisfies Record<string, Ramp>;
