import type { PixelCanvas } from '@core/pixel';
import { PALETTE, RAMPS, type Ramp } from '../_theme';
import { Part, type Point } from './_parts';
import type { Outfit, View } from './_raccoon';

type Body = Outfit['body'];
type Headwear = NonNullable<Outfit['headwear']>;

/** Draws one thing over the other, such as a tie over a shirt or glasses over the hair. */
export const layers =
  <Arguments extends unknown[]>(...draws: ((...values: Arguments) => void)[]) =>
  (...values: Arguments) =>
    draws.forEach((draw) => draw(...values));

const onFront =
  (paint: (pixels: PixelCanvas) => void): Body =>
  (part, view) => {
    if (view === 'front') part.inside(paint);
  };

const onBack =
  (paint: (pixels: PixelCanvas) => void): Body =>
  (part, view) => {
    if (view === 'back') part.inside(paint);
  };

// Bodies. The front turns a little to the right: its middle is at x = 34.

export const tie = ({ base, dark }: Ramp, isLoose = false): Body =>
  onFront((pixels) => {
    const top = isLoose ? 43 : 40;
    pixels.fillPolygon([[32, top], [36, top], [35, top + 3], [33, top + 3]], dark);
    pixels.fillPolygon([[33, top + 3], [35, top + 3], [37, 54], [34, 57], [32, 54]], base);
  });

export const collar = (color: string): Body =>
  layers<[Part, View]>(
    onFront((pixels) => {
      pixels.fillPolygon([[26, 39], [33, 39], [34, 42], [30, 45]], color);
      pixels.fillPolygon([[42, 39], [35, 39], [34, 42], [38, 45]], color);
    }),
    onBack((pixels) => pixels.rect(26, 41, 13, 2, color)),
  );

export const belt = onFront((pixels) => {
  pixels.rect(20, 57, 25, 2, RAMPS.brown.dark).rect(33, 57, 3, 2, RAMPS.lamp.base);
});

/** A blazer or a coat over a shirt, open down to `closed`. */
export const lapels = (coat: Ramp, shirt: string, closed = 54): Body =>
  layers<[Part, View]>(
    onFront((pixels) => {
      pixels.fillPolygon([[25, 39], [42, 39], [40, 46], [34, closed], [28, 46]], coat.dark);
      pixels.fillPolygon([[28, 39], [40, 39], [38, 45], [34, closed - 3], [30, 45]], shirt);
      pixels.vSpan(34, closed, 66, coat.dark).set(36, closed + 2, coat.lit);
    }),
    onBack((pixels) => pixels.vSpan(32, 52, 66, coat.dark)),
  );

/** Fully open, with the shirt in sight from top to bottom. */
export const open = (coat: Ramp, shirt: string): Body =>
  onFront((pixels) => {
    pixels.fillPolygon([[29, 39], [40, 39], [39, 47], [38, 66], [31, 66], [30, 47]], coat.dark);
    pixels.fillPolygon([[30, 39], [39, 39], [38, 47], [37, 66], [32, 66], [31, 47]], shirt);
  });

/** The sleeves keep the color of the top. */
export const vest = (cloth: Ramp): Body =>
  layers<[Part, View]>(
    onFront((pixels) => {
      pixels.rect(23, 40, 20, 22, cloth.base);
      pixels.hSpan(59, 22, 43, cloth.dark);
    }),
    onBack((pixels) => pixels.rect(23, 42, 19, 20, cloth.base)),
  );

/** Where a vest or a sweater lets the shirt show. */
export const neck = (color: string): Body =>
  onFront((pixels) => pixels.fillPolygon([[28, 39], [40, 39], [34, 48]], color));

export const stripes = (color: string): Body => (part) => {
  part.inside((pixels) => {
    for (let y = 45; y <= 57; y += 4) pixels.rect(20, y, 25, 2, color);
  });
};

export const plaid = (across: string, down: string): Body => (part) => {
  part.inside((pixels) => {
    for (let y = 43; y <= 58; y += 5) pixels.hSpan(y, 20, 45, across);
    for (const x of [24, 29, 39, 43]) pixels.vSpan(x, 39, 62, down);
  });
};

export const suspenders = (color: string): Body =>
  layers<[Part, View]>(
    onFront((pixels) => pixels.rect(27, 39, 2, 22, color).rect(39, 39, 2, 22, color)),
    onBack((pixels) => pixels.line(26, 39, 37, 60, color).line(27, 39, 38, 60, color).line(38, 39, 27, 60, color).line(37, 39, 26, 60, color)),
  );

/** The detective's badge, on a chain. */
export const badge = onFront((pixels) => {
  pixels.line(30, 41, 34, 49, RAMPS.steel.lit).line(38, 41, 34, 49, RAMPS.steel.lit);
  pixels.rect(32, 49, 5, 6, RAMPS.lamp.base).rect(33, 50, 3, 3, RAMPS.lamp.dark);
});

export const apron = ({ base, dark, lit }: Ramp): Body =>
  layers<[Part, View]>(
    onFront((pixels) => {
      pixels.fillPolygon([[29, 46], [39, 46], [42, 52], [43, 62], [25, 62], [26, 52]], base);
      pixels.line(29, 46, 27, 39, base).line(39, 46, 41, 39, base).hSpan(52, 25, 43, dark);
      pixels.rect(30, 55, 8, 4, lit);
    }),
    onBack((pixels) => pixels.hSpan(52, 21, 43, base).rect(30, 52, 5, 3, dark)),
  );

export const buttons = (color: string): Body =>
  onFront((pixels) => {
    for (const y of [46, 50, 54]) pixels.rect(31, y, 1, 2, color).rect(37, y, 1, 2, color);
  });

export const necklace = (color: string): Body =>
  onFront((pixels) => {
    pixels.line(29, 41, 34, 47, color).line(39, 41, 34, 47, color).rect(33, 47, 3, 3, color);
  });

export const scarf = ({ base, dark }: Ramp): Body => (part, view) => {
  part.inside((pixels) => {
    pixels.fillPolygon([[25, 39], [41, 39], [39, 44], [34, 46], [28, 44]], base);
    if (view === 'front') pixels.fillPolygon([[36, 43], [40, 43], [41, 55], [37, 55]], base).hSpan(53, 37, 41, dark);
  });
};

/** The captain's stars and badge. */
export const uniform = onFront((pixels) => {
  pixels.rect(24, 41, 3, 2, RAMPS.lamp.base).rect(41, 41, 2, 2, RAMPS.lamp.base);
  pixels.rect(38, 47, 4, 4, RAMPS.lamp.base).set(39, 48, RAMPS.lamp.lit);
  pixels.rect(26, 48, 4, 2, RAMPS.lamp.dark);
});

// Heads.

export type HairCut = 'short' | 'parted' | 'spiky' | 'long' | 'curly' | 'bun' | 'bangs';

const FRINGES: Record<HairCut, Point[]> = {
  short: [[18, 24], [20, 16], [26, 12], [35, 11], [43, 14], [47, 20], [47, 24], [43, 20], [36, 18], [29, 20], [23, 20]],
  parted: [[17, 26], [19, 16], [26, 12], [39, 12], [45, 16], [48, 26], [44, 23], [37, 21], [34, 15], [31, 21], [23, 22]],
  spiky: [[18, 24], [19, 15], [23, 15], [25, 9], [29, 12], [33, 7], [36, 11], [41, 8], [42, 13], [46, 13], [47, 24], [41, 19], [34, 20], [26, 19]],
  long: [[16, 29], [18, 16], [26, 11], [39, 11], [46, 16], [49, 29], [45, 24], [39, 18], [35, 14], [29, 19], [21, 24]],
  curly: [[15, 28], [16, 19], [20, 18], [21, 12], [27, 13], [30, 9], [35, 12], [41, 9], [43, 14], [48, 17], [49, 28], [45, 24], [40, 20], [34, 21], [27, 20], [20, 24]],
  bun: [[18, 24], [20, 16], [26, 12], [39, 12], [45, 16], [47, 24], [42, 18], [34, 15], [25, 18]],
  bangs: [[16, 29], [18, 16], [26, 11], [39, 11], [46, 16], [49, 29], [46, 23], [40, 23], [34, 22], [27, 23], [20, 24]],
};

const isLong = (cut: HairCut) => cut === 'long' || cut === 'curly' || cut === 'bangs';

const behind = (cut: HairCut): Point[] =>
  cut === 'curly'
    ? [[12, 24], [20, 15], [44, 15], [52, 24], [54, 34], [51, 45], [44, 50], [20, 50], [12, 46], [10, 35]]
    : [[14, 24], [20, 15], [44, 15], [50, 24], [51, 46], [44, 49], [20, 49], [13, 47]];

export function hair(cut: HairCut, ramp: Ramp): Pick<Outfit, 'behindHead' | 'headwear'> {
  return {
    behindHead: (target, drop, view) => {
      if (view === 'front' && isLong(cut)) new Part().shape(behind(cut), ramp).stamp(target, 0, drop);
    },
    headwear: (target, drop, view) => {
      if (cut === 'bun') new Part().shape([[28, 5], [36, 5], [39, 9], [37, 14], [27, 14], [25, 9]], ramp).stamp(target, 0, drop);
      if (view === 'front') {
        new Part().shape(FRINGES[cut], ramp).stamp(target, 0, drop);
        return;
      }
      const nape = isLong(cut) ? 48 : 34;
      new Part()
        .shape([[17, 27], [19, 16], [26, 11], [39, 11], [45, 16], [47, 27], [46, nape - 4], [40, nape], [24, nape], [18, nape - 4]], ramp)
        .inside((pixels) => pixels.line(26, nape - 8, 27, nape, ramp.dark).line(37, nape - 8, 36, nape, ramp.dark))
        .stamp(target, 0, drop);
    },
  };
}

const onFace =
  (paint: (pixels: PixelCanvas, drop: number) => void): Headwear =>
  (target, drop, view) => {
    if (view === 'front') paint(target, drop);
  };

export const glasses = (color: string = PALETTE.ink): Headwear =>
  onFace((pixels, drop) => {
    for (const x of [23, 37]) {
      pixels.hSpan(26 + drop, x, x + 8, color).hSpan(34 + drop, x, x + 8, color);
      pixels.vSpan(x, 26 + drop, 34 + drop, color).vSpan(x + 8, 26 + drop, 34 + drop, color);
    }
    pixels.hSpan(28 + drop, 31, 37, color).hSpan(28 + drop, 16, 23, color).hSpan(28 + drop, 45, 48, color);
  });

export const moustache = ({ base }: Ramp): Headwear =>
  onFace((pixels, drop) => {
    pixels.hSpan(36 + drop, 32, 40, base).hSpan(37 + drop, 31, 34, base).hSpan(37 + drop, 38, 41, base);
  });

export const goatee = ({ base }: Ramp): Headwear =>
  onFace((pixels, drop) => {
    pixels.hSpan(36 + drop, 32, 34, base).hSpan(36 + drop, 38, 40, base);
    pixels.hSpan(39 + drop, 32, 40, base).hSpan(40 + drop, 33, 39, base).hSpan(41 + drop, 34, 38, base);
  });

export const flowers: Headwear = (target, drop) => {
  for (const [x, y, ramp] of [[21, 16, RAMPS.pink], [28, 12, RAMPS.lamp], [35, 11, RAMPS.scarlet], [42, 14, RAMPS.cream]] as const) {
    new Part().shape([[x, y], [x + 3, y], [x + 4, y + 2], [x + 3, y + 4], [x, y + 4], [x - 1, y + 2]], ramp).stamp(target, 0, drop);
  }
};

export const chefHat: Headwear = (target, drop) => {
  new Part()
    .shape([[22, 10], [20, 4], [25, 0], [31, 2], [36, 0], [42, 3], [42, 9], [40, 11]], RAMPS.cream)
    .stamp(target, 0, drop);
  new Part().shape([[23, 9], [41, 9], [41, 15], [23, 15]], RAMPS.cream).stamp(target, 0, drop);
};

export const captainCap: Headwear = (target, drop, view) => {
  new Part()
    .shape([[17, 14], [16, 8], [24, 4], [40, 4], [48, 8], [47, 14], [45, 18], [19, 18]], RAMPS.navy)
    .inside((pixels) => pixels.rect(17, 14, 30, 3, RAMPS.lamp.dark))
    .stamp(target, 0, drop, (pixels) => {
      if (view === 'front') pixels.rect(32, 8, 5, 5, RAMPS.lamp.base).rect(33, 9, 2, 2, RAMPS.lamp.lit);
    });
  if (view === 'front') {
    new Part().shape([[23, 18], [45, 18], [48, 22], [26, 22]], RAMPS.leather).stamp(target, 0, drop);
  }
};

/** Worn by the raccoon of the app icon. */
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
