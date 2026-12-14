import { PixelCanvas } from '@core/pixel';
import { PALETTE, RAMPS, type Ramp } from '../_theme';
import { HEIGHT, Part, type Point, pointAt, WIDTH } from './_parts';

export type View = 'front' | 'back';

export interface Pose {
  /** How far the body is lowered. */
  drop: number;
  /** Where each foot is, from its place when standing. Left and right as seen on screen. */
  feet: [Point, Point];
  /** Where each hand is, from its place when standing. */
  hands: [Point, Point];
  tailSway: number;
  /** The thighs go forward, toward the bottom of the screen or away from it. */
  isSitting?: boolean;
  isBlinking?: boolean;
}

export interface Outfit {
  top: Ramp;
  trousers: Ramp;
  /** How much the top goes below the waist, for a long coat. */
  coatLength?: number;
  body: (part: Part, view: View) => void;
  /** Drawn behind the body, such as long hair, which moves by `drop`. */
  behindHead?: (target: PixelCanvas, drop: number, view: View) => void;
  /** Drawn over the head, which moves by `drop`. */
  headwear?: (target: PixelCanvas, drop: number, view: View) => void;
  /** Carried on the back: behind the body in the front view, over it in the back view. */
  pack?: (target: PixelCanvas, drop: number, view: View) => void;
  /** Held in the hand on the right of the screen. */
  held?: (target: PixelCanvas, hand: Point, drop: number) => void;
}

const same = (ramp: Ramp) => () => ramp;

export function drawRaccoon(view: View, pose: Pose, outfit: Outfit): PixelCanvas {
  const target = new PixelCanvas(WIDTH, HEIGHT);
  if (view === 'front') {
    drawTail(target, pose, [[25, 58], [7, 64], [6, 46], [14 + pose.tailSway, 35]]);
    outfit.pack?.(target, pose.drop, view);
    outfit.behindHead?.(target, pose.drop, view);
    if (!pose.isSitting) drawLegs(target, pose, outfit);
    drawBody(target, pose, outfit, view);
    if (pose.isSitting) drawLap(target, pose, outfit);
    drawHead(target, pose, view);
    outfit.headwear?.(target, pose.drop, view);
    drawArms(target, pose, outfit);
    return target;
  }
  drawLegs(target, pose, outfit);
  drawArms(target, pose, outfit);
  drawBody(target, pose, outfit, view);
  outfit.pack?.(target, pose.drop, view);
  drawHead(target, pose, view);
  outfit.headwear?.(target, pose.drop, view);
  drawTail(target, pose, [[31, 57], [22, 70], [8, 64], [11 + pose.tailSway, 46]]);
  return target;
}

function drawTail(target: PixelCanvas, pose: Pose, curve: Point[]): void {
  const radius = (t: number) => 2.5 + 3.2 * Math.sin(Math.PI * Math.min(1, t * 0.85 + 0.08));
  const rings = (t: number) => (Math.floor(t * 8) % 2 === 1 || t > 0.94 ? RAMPS.mask : RAMPS.fur);
  new Part().tube(curve, radius, rings).stamp(target, 0, pose.drop);
}

function drawLegs(target: PixelCanvas, pose: Pose, outfit: Outfit): void {
  const hips: Point[] = [[27, 57], [37, 57]];
  hips.forEach(([x, y], side) => {
    const [dx, dy] = pose.feet[side];
    const foot: Point = [x + dx, 71 + dy];
    new Part()
      .shape([[foot[0] - 3, foot[1] - 2], [foot[0] + 3, foot[1] - 2], [foot[0] + 5, foot[1] + 1],
        [foot[0] + 4, foot[1] + 3], [foot[0] - 3, foot[1] + 3]], RAMPS.mask)
      .stamp(target);
    new Part()
      .tube([[x, y + pose.drop], [foot[0], foot[1] - 4]], () => 3, same(outfit.trousers))
      .stamp(target);
  });
}

/** Seen from the front, the thighs come toward the camera, over the body. */
function drawLap(target: PixelCanvas, pose: Pose, outfit: Outfit): void {
  const hips: Point[] = [[37, 57], [28, 59]];
  for (const [x, y] of hips) {
    const knee: Point = [x + 8, y + pose.drop + 3];
    const foot: Point = [knee[0] + 1, knee[1] + 9];
    new Part()
      .shape([[foot[0] - 3, foot[1] - 1], [foot[0] + 3, foot[1] - 1], [foot[0] + 5, foot[1] + 2],
        [foot[0] + 4, foot[1] + 3], [foot[0] - 3, foot[1] + 3]], RAMPS.mask)
      .stamp(target);
    new Part()
      .tube([[x, y + pose.drop], knee], () => 3, same(outfit.trousers))
      .tube([knee, [foot[0], foot[1] - 4]], () => 3, same(outfit.trousers))
      .stamp(target);
  }
}

function drawBody(target: PixelCanvas, pose: Pose, outfit: Outfit, view: View): void {
  const hem = 60 + (outfit.coatLength ?? 0);
  const part = new Part().shape(
    [[25, 39], [39, 39], [42, 45], [43, hem - 3], [40, hem], [24, hem], [21, hem - 3], [22, 45]],
    outfit.top,
  );
  outfit.body(part, view);
  part.stamp(target, 0, pose.drop);
}

function drawArms(target: PixelCanvas, pose: Pose, outfit: Outfit): void {
  const shoulders: Point[] = [[23, 45], [41, 45]];
  const hands: Point[] = [[20, 58], [44, 58]];
  shoulders.forEach((shoulder, side) => {
    const [dx, dy] = pose.hands[side];
    const hand: Point = [hands[side][0] + dx, hands[side][1] + dy];
    if (side === 1) outfit.held?.(target, hand, pose.drop);
    new Part().tube([hand], () => 2, same(RAMPS.mask)).stamp(target, 0, pose.drop);
    const sleeve = pointAt([shoulder, hand], 0.7);
    new Part().tube([shoulder, sleeve], () => 2, same(outfit.top)).stamp(target, 0, pose.drop);
  });
}

export function drawHead(target: PixelCanvas, pose: Pose, view: View): void {
  const inner = view === 'front' ? RAMPS.mask : RAMPS.fur;
  const ear = (outer: Point[], innerShape: Point[]) =>
    new Part()
      .shape(outer, RAMPS.fur)
      .inside((pixels) => pixels.fillPolygon(innerShape, inner.base))
      .stamp(target, 0, pose.drop);
  ear([[17, 23], [16, 12], [19, 9], [23, 10], [29, 18]], [[19, 20], [19, 13], [21, 13], [25, 18]]);
  ear([[37, 18], [42, 10], [46, 9], [48, 12], [47, 23]], [[40, 18], [44, 13], [46, 13], [46, 20]]);

  const head = new Part().shape(
    [[21, 19], [27, 16], [38, 16], [43, 19], [47, 25], [48, 30], [47, 35], [41, 39], [34, 41],
      [26, 40], [19, 38], [15, 34], [15, 29], [17, 24]],
    RAMPS.fur,
  );
  if (view === 'back') {
    head.inside((pixels) => {
      pixels.fillPolygon([[30, 14], [36, 14], [35, 24], [33, 31], [31, 24]], RAMPS.mask.base);
      pixels.line(26, 35, 28, 38, RAMPS.fur.dark).line(32, 36, 33, 39, RAMPS.fur.dark).line(40, 35, 38, 38, RAMPS.fur.dark);
    });
    head.stamp(target, 0, pose.drop);
    return;
  }
  head
    .inside((pixels) => {
      pixels.fillPolygon([[13, 31], [20, 34], [28, 35], [30, 42], [20, 39]], RAMPS.cream.base);
      pixels.fillPolygon([[50, 33], [46, 34], [41, 35], [40, 41], [48, 38]], RAMPS.cream.base);
      pixels.fillPolygon([[16, 29], [19, 25], [25, 21], [31, 20], [33, 23], [33, 28], [18, 30]], RAMPS.cream.base);
      pixels.fillPolygon([[37, 28], [37, 23], [39, 20], [43, 21], [47, 25], [49, 30]], RAMPS.cream.base);
      pixels.fillPolygon([[34, 14], [37, 14], [36, 24], [37, 31], [34, 31], [35, 24]], RAMPS.mask.base);
      pixels.fillPolygon([[14, 32], [20, 27], [26, 24], [31, 24], [34, 28], [33, 33], [28, 36], [20, 36]], RAMPS.mask.base);
      pixels.fillPolygon([[37, 28], [39, 24], [43, 24], [49, 30], [49, 34], [45, 35], [40, 35], [37, 33]], RAMPS.mask.base);
      pixels.fillPolygon([[29, 37], [33, 33], [39, 33], [42, 36], [41, 41], [30, 41]], RAMPS.cream.base);
    })
    .stamp(target, 0, pose.drop, (pixels) => drawFace(pixels, pose.isBlinking ?? false));
}

function drawFace(pixels: PixelCanvas, isBlinking: boolean): void {
  pixels.rect(34, 33, 5, 2, PALETTE.ink).hSpan(35, 35, 37, PALETTE.ink);
  pixels.set(35, 33, RAMPS.mask.lit);
  pixels.set(36, 37, PALETTE.ink).hSpan(38, 34, 35, PALETTE.ink).hSpan(38, 37, 38, PALETTE.ink);
  for (const x of [25, 39]) {
    if (isBlinking) {
      pixels.hSpan(30, x, x + 4, RAMPS.cream.dark);
      continue;
    }
    pixels.rect(x, 28, 5, 4, PALETTE.white);
    pixels.hSpan(27, x + 1, x + 3, PALETTE.white).hSpan(32, x + 1, x + 3, PALETTE.white);
    pixels.rect(x + 1, 28, 3, 5, PALETTE.ink);
    pixels.set(x + 1, 28, PALETTE.white).set(x + 1, 29, PALETTE.white);
  }
}
