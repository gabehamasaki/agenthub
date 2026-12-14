import type { Point } from './_parts';
import type { Pose, View } from './_raccoon';

const STILL: Point = [0, 0];

const IDLE: Pose[] = [
  { drop: 0, feet: [STILL, STILL], hands: [STILL, STILL], tailSway: 0 },
  { drop: 1, feet: [STILL, STILL], hands: [STILL, STILL], tailSway: 1 },
  { drop: 1, feet: [STILL, STILL], hands: [STILL, STILL], tailSway: 2, isBlinking: true },
  { drop: 0, feet: [STILL, STILL], hands: [STILL, STILL], tailSway: 1 },
];

/** Steps follow the diagonal of the floor: 2 px across for each 1 px down, or up in the back view. */
function walk(view: View): Pose[] {
  const slope = view === 'front' ? 1 : -1;
  const ahead: Point = [4, 2 * slope];
  const behind: Point = [-4, -2 * slope];
  const lifted: Point = [0, -3];
  return [
    { drop: 1, feet: [ahead, behind], hands: [[-3, -1], [3, -1]], tailSway: 0 },
    { drop: 0, feet: [STILL, lifted], hands: [STILL, STILL], tailSway: 2 },
    { drop: 1, feet: [behind, ahead], hands: [[3, -1], [-3, -1]], tailSway: 3 },
    { drop: 0, feet: [lifted, STILL], hands: [STILL, STILL], tailSway: 1 },
  ];
}

const SEATED_DROP = 4;

/** Sitting at the desk, typing. From behind only the elbows show. */
function work(view: View): Pose[] {
  const [left, right]: [Point, Point] = view === 'front' ? [[9, -5], [-5, -5]] : [[-2, -8], [2, -8]];
  const raised = ([x, y]: Point): Point => [x, y - 2];
  const seated = { drop: SEATED_DROP, feet: [STILL, STILL] as Pose['feet'], isSitting: true };
  return [
    { ...seated, hands: [raised(left), right], tailSway: 0 },
    { ...seated, hands: [left, raised(right)], tailSway: 1 },
    { ...seated, hands: [raised(left), right], tailSway: 2 },
    { ...seated, hands: [left, raised(right)], tailSway: 1 },
  ];
}

/** Resting on a couch, with the hands on the lap. */
const SIT: Pose[] = IDLE.map((pose) => ({
  ...pose,
  drop: SEATED_DROP + pose.drop,
  hands: [[7, -3], [-4, -2]],
  isSitting: true,
}));

export const FRAMES: { view: View; pose: Pose }[] = [];
export const ANIMATIONS: Record<string, number[]> = {};

for (const view of ['front', 'back'] as const) {
  for (const [name, poses] of Object.entries({ idle: IDLE, walk: walk(view), work: work(view), sit: SIT })) {
    ANIMATIONS[`${name}-${view}`] = poses.map((pose) => FRAMES.push({ view, pose }) - 1);
  }
}
