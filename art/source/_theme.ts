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
  lamp: { lit: '#ffe08f', base: '#ffc94a', dark: '#d99a1f' },
} satisfies Record<string, Ramp>;
