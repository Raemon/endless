import { distance } from "@/lib/math";
import { otherHand, PA, type Point, type RigHand, type RigPlayer } from "../climber/pa";

const T = PA.TUNE;

/** How much further than its arm a shoulder gives, for a hand reaching out and for the one holding on, in metres. */
const REACHING_GIVE = 0.14;
const HOLDING_GIVE = 0.04;
/** The rig lets a hand take hold this far from its shoulder; short of it by a little, so that what is offered is taken. */
const TAKES_WITHIN = T.armLen + 0.3 - 0.06;
/** The body settles between two holds in a few rounds of the rig's own sums. */
const ROUNDS = 12;
const NEAR_ENOUGH = 0.01;
/** The body creeps to where it leans, along rock that is in the way, and catches its head under it: in moves no longer than this, and so many at most. */
const CREEP = 0.08;
const MOST_MOVES = 20;
const NO_MOVE = 1e-3;
/** Held under rock, it stays so far short of where it leans: what it gets past by less than this it does not get past. */
const SHORT = 0.03;

/** Where the eye comes to as they lean out to put a hand on a spot, the other hand staying where it holds; nothing if no
 * lean brings it there. These are the sums the rig itself moves a hanging body by. */
export function leanTo(climber: RigPlayer, hand: RigHand, spot: Point): Point | null {
  const held = otherHand(climber, hand).hold;
  if (!held) return null;
  const { x: nx, z: nz } = climber.hn;
  const eye = { ...climber.eye };
  const reaches = [
    { at: shoulderedFrom(climber, held, -hand.side), give: HOLDING_GIVE },
    { at: shoulderedFrom(climber, spot, hand.side), give: REACHING_GIVE },
  ];
  const offWall = Math.max(held.x * nx + held.z * nz, spot.x * nx + spot.z * nz) + T.standoff;
  const highest = Math.min(Math.max(held.y, spot.y) + T.liftMax, Math.min(held.y, spot.y) + T.pressMax);
  for (let round = 0; round < ROUNDS; round++) {
    const off = eye.x * nx + eye.z * nz - offWall;
    eye.x -= nx * off;
    eye.z -= nz * off;
    for (const { at, give } of reaches) drawWithin(eye, at, T.armLen + give);
    eye.y = Math.min(eye.y, highest);
  }
  return reaches.every(({ at, give }) => distance(eye, at) <= T.armLen + give + NEAR_ENOUGH) ? eye : null;
}

/** Whether, with the rock about them, the body gets near enough to where it would lean for the hand to take hold. */
export function canLeanTo(climber: RigPlayer, hand: RigHand, spot: Point): boolean {
  const eye = leanTo(climber, hand, spot);
  if (!eye) return !otherHand(climber, hand).hold;
  const { pos } = climber;
  const { x, y, z } = pos;
  const sideways = Math.hypot(eye.x - x, eye.z - z);
  const share = Math.max(0, 1 - SHORT / Math.max(SHORT, sideways));
  creepTo(climber, { x: x + (eye.x - x) * share, y: eye.y - T.hangEye, z: z + (eye.z - z) * share });
  const shoulder = climber.shoulder(hand, { x: 0, y: 0, z: 0 }, pos.x, pos.y + T.hangEye, pos.z);
  Object.assign(pos, { x, y, z });
  return distance(shoulder, spot) <= TAKES_WITHIN;
}

function creepTo(climber: RigPlayer, to: Point) {
  const { pos } = climber;
  for (let move = 0; move < MOST_MOVES; move++) {
    const was = { ...pos };
    const share = Math.min(1, CREEP / Math.max(CREEP, distance(pos, to)));
    PA.Player.prototype.moveCollide.call(climber, (to.x - was.x) * share, (to.y - was.y) * share, (to.z - was.z) * share, false, moved);
    if (distance(pos, was) < NO_MOVE) return;
  }
}
const moved = { hx: false, hz: false, hy: 0 };

/** Where the eye is when a hand on this spot is right in front of its own shoulder. */
function shoulderedFrom({ hn }: RigPlayer, { x, y, z }: Point, side: number): Point {
  return { x: x - side * T.shoulderW * hn.z, y: y + T.shoulderDrop, z: z + side * T.shoulderW * hn.x };
}

function drawWithin(eye: Point, at: Point, most: number) {
  const away = distance(eye, at);
  if (away <= most) return;
  const share = most / away;
  eye.x = at.x + (eye.x - at.x) * share;
  eye.y = at.y + (eye.y - at.y) * share;
  eye.z = at.z + (eye.z - at.z) * share;
}
