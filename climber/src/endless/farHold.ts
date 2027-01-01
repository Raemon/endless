import { clamp } from "@/lib/math";
import { isOnFoot, PA, type Point, type RigHand, type RigHold, type RigLedge } from "../climber/pa";
import type { HillClimber } from "./climber";
import { canLeanTo } from "./lean";

const T = PA.TUNE;
/** How far off a hold is made out, in metres, and how near the line of sight it must be to be what is looked at. */
const MADE_OUT = 6;
const LOOKED_AT = 0.3;
/** Edges are felt for along the line of sight, a stride at a time. */
const STRIDE = 1;
const ABOUT_A_STRIDE = STRIDE / 2 + LOOKED_AT;
/** Nearer than this to a hold, a spot is that hold. */
const SAME_SPOT = 0.16;
/** On foot, hands take nothing further under the eye than this (`findGrip`). */
const LOWEST_ON_FOOT = 0.32;
/** Just clear of an edge, out from it and over it: where it is seen. */
const OUT = 0.03;
const OVER = 0.02;

/** The hold looked at, near or far, if nothing hides it and no hand has it. */
export function holdInSight(climber: HillClimber): RigHold | null {
  const { hills } = climber;
  hills.isAiming = true;
  const found = edgesInSight(climber).find(({ hold }) => isPlain(climber, hold));
  hills.isAiming = false;
  return found?.hold ?? null;
}

/** Whether only the length of an arm keeps a hand from it. */
export function isBeyond(climber: HillClimber, hand: RigHand, hold: RigHold): boolean {
  if (climber.mode === "hang") return !canLeanTo(climber, hand, hold);
  const shoulder = climber.shoulder(hand, { x: 0, y: 0, z: 0 });
  return distance(shoulder, hold) > (climber.onGround ? T.groundReach : T.freeReach);
}

export const isSameSpot = (a: Point, b: Point) => distance(a, b) < SAME_SPOT;

/** Spots on the edges beside the line of sight, those nearest to it first. */
function edgesInSight(climber: HillClimber): { hold: RigHold; off: number }[] {
  const { hills, look } = climber;
  const from = eyeOf(climber);
  const long = MADE_OUT * Math.min(1, hills.raycast(from.x, from.y, from.z, look.x * MADE_OUT, look.y * MADE_OUT, look.z * MADE_OUT));
  const edges = new Set<RigLedge>();
  for (let along = STRIDE / 2; along < long + STRIDE / 2; along += STRIDE) {
    const { x, y, z } = onward(from, look, Math.min(along, long));
    for (const edge of hills.ledgesNear(x, z, ABOUT_A_STRIDE, near, y - ABOUT_A_STRIDE, y + ABOUT_A_STRIDE)) edges.add(edge);
  }
  return [...edges]
    .map((edge) => nearestTo(climber, edge, from, long))
    .filter(({ off }) => off < LOOKED_AT)
    .sort((a, b) => a.off - b.off);
}
const near: RigLedge[] = [];

/** The spot on an edge nearest to the line of sight, and how far off it that is. */
function nearestTo(climber: HillClimber, edge: RigLedge, from: Point, long: number) {
  const { look } = climber;
  const [lookAlong, start] = edge.alongZ ? [look.z, from.z] : [look.x, from.x];
  const corner = climber.makeHold(edge, start);
  const ahead = (corner.x - from.x) * look.x + (corner.y - from.y) * look.y + (corner.z - from.z) * look.z;
  const meets = clamp(ahead / Math.max(1e-5, 1 - lookAlong * lookAlong), 0, long);
  const hold = climber.makeHold(edge, clamp(start + lookAlong * meets, edge.lo, edge.hi));
  const abreast = (hold.x - from.x) * look.x + (hold.y - from.y) * look.y + (hold.z - from.z) * look.z;
  return { hold, off: distance(hold, onward(from, look, clamp(abreast, 0, long))) };
}

/** Whether a hold faces them, in plain sight, with no hand on it, and no lower than hands go. */
function isPlain(climber: HillClimber, hold: RigHold): boolean {
  const from = eyeOf(climber);
  const { x, y, z, nx, nz } = hold;
  if ((from.x - x) * nx + (from.z - z) * nz < OUT) return false;
  if (isOnFoot(climber) && y < climber.eye.y - LOWEST_ON_FOOT) return false;
  if (climber.hands.some((hand) => hand.hold && isSameSpot(hand.hold, hold))) return false;
  return climber.hills.raycast(from.x, from.y, from.z, x + nx * OUT - from.x, y + OVER - from.y, z + nz * OUT - from.z) >= 1;
}

const eyeOf = ({ aim, eye }: HillClimber): Point => (aim.on ? aim : eye);
const onward = (from: Point, way: Point, far: number): Point => ({ x: from.x + way.x * far, y: from.y + way.y * far, z: from.z + way.z * far });
const distance = (a: Point, b: Point) => Math.hypot(a.x - b.x, a.y - b.y, a.z - b.z);
