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
  couch: { lit: '#e8a765', base: '#cc8140', dark: '#9a5a2c' },
  laminate: { lit: '#d9c6a5', base: '#bda684', dark: '#98825f' },
  mustard: { lit: '#e6cf7a', base: '#c9a94a', dark: '#9c7f33' },
  slate: { lit: '#79839a', base: '#596279', dark: '#41485c' },
  leather: { lit: '#4d4a55', base: '#34323b', dark: '#24222a' },
  navy: { lit: '#5a6b9c', base: '#3c4a78', dark: '#2a3557' },
  pink: { lit: '#f4c3cf', base: '#e39aae', dark: '#b87088' },
  sky: { lit: '#cfe0ee', base: '#a9c3da', dark: '#7f9cb8' },
  brick: { lit: '#c9705c', base: '#a64c40', dark: '#78342f' },
  brown: { lit: '#8a6248', base: '#664632', dark: '#4a3124' },
  raven: { lit: '#4a4350', base: '#2f2a35', dark: '#201c25' },
  blond: { lit: '#f3dc94', base: '#dcb95f', dark: '#b08d3f' },
  auburn: { lit: '#b0714a', base: '#8a5034', dark: '#643723' },
  ginger: { lit: '#d98a52', base: '#b3612f', dark: '#854320' },
  parquet: { lit: '#c7a27c', base: '#b48c66', dark: '#94704f' },
  carpet: { lit: '#8f7ea3', base: '#7d6c92', dark: '#69597d' },
  teal: { lit: '#74c5bd', base: '#459a98', dark: '#2f7079' },
} satisfies Record<string, Ramp>;
