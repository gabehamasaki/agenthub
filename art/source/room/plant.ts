import { PixelCanvas } from '@core/pixel';
import { stampPixels } from '../_pixels';
import { PALETTE, RAMPS, type Ramp } from '../_theme';
import { defineFurniture, type IsoCanvas } from './_iso';

type Point = [number, number];

function drawLeaf(target: PixelCanvas, outline: Point[], vein: [Point, Point], ramp: Ramp): void {
  const leaf = new PixelCanvas(target.width, target.height);
  leaf.fillPolygon(outline, ramp.base).line(...vein[0], ...vein[1], ramp.lit).addOutline(PALETTE.ink);
  stampPixels(leaf, target);
}

export function drawPlant(canvas: IsoCanvas): void {
  const { leaf, cream } = RAMPS;
  const shaded: Ramp = { lit: leaf.base, base: leaf.dark, dark: leaf.dark };
  const { pixels } = canvas;
  drawLeaf(pixels, [[31, 46], [24, 30], [26, 12], [31, 4], [36, 14], [36, 32]], [[31, 8], [31, 42]], shaded);
  drawLeaf(pixels, [[31, 48], [18, 38], [10, 24], [12, 16], [22, 22], [30, 36]], [[14, 20], [28, 42]], leaf);
  drawLeaf(pixels, [[32, 48], [34, 34], [42, 20], [52, 15], [53, 25], [44, 40]], [[50, 19], [35, 42]], leaf);
  drawLeaf(pixels, [[30, 50], [18, 48], [8, 42], [7, 36], [18, 37], [29, 44]], [[10, 39], [27, 47]], shaded);
  drawLeaf(pixels, [[33, 50], [36, 43], [46, 37], [56, 37], [54, 44], [44, 49]], [[53, 40], [36, 47]], shaded);
  drawLeaf(pixels, [[32, 51], [26, 42], [26, 30], [32, 24], [37, 32], [37, 43]], [[32, 28], [32, 47]], leaf);
  const pot = new PixelCanvas(pixels.width, pixels.height);
  pot
    .fillPolygon([[23, 51], [41, 51], [38, 66], [35, 68], [29, 68], [26, 66]], cream.base)
    .fillPolygon([[36, 51], [41, 51], [38, 66], [35, 68]], cream.dark)
    .rect(21, 47, 23, 5, cream.lit)
    .rect(39, 47, 5, 5, cream.dark)
    .hSpan(58, 25, 39, RAMPS.scarlet.base)
    .hSpan(59, 25, 39, RAMPS.scarlet.base)
    .addOutline(PALETTE.ink);
  stampPixels(pot, pixels);
}

export default defineFurniture(1, 1, 44, drawPlant);
