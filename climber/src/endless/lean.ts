import { PA, type Point, type RigHand, type RigPlayer } from "../climber/pa";

const T = PA.TUNE;

/** How much further than its arm a shoulder gives, for a hand reaching out and for the one holding on, in metres. */
const REACHING_GIVE = 0.14;
const HOLDING_GIVE = 0.04;
/** The rig lets a hand take hold this far from its shoulder; short of it by a little, so that what is offered is taken. */
const TAKES_WITHIN = T.armLen + 0.3 - 0.06;
/** The body settles between two holds in a few rounds of the rig's own sums. */
const ROUNDS = 12;
const NEAR_ENOUGH = 0.01;
/** A body held back by rock slides along it: how many times it is moved on toward where it leans. */
const SLIDES = 3;

/** Where the eye comes to as they lean out to put a hand on a spot, the other hand staying where it holds; nothing if no
 * lean brings it there. These are the sums the rig itself moves a hanging body by. */
export function leanTo(climber: RigPlayer, hand: RigHand, spot: Point): Point | null {
  const held = climber.hands[hand.side < 0 ? 1 : 0].hold;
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
  if (!eye) return !climber.hands[hand.side < 0 ? 1 : 0].hold;
  const { pos } = climber;
  const { x, y, z } = pos;
  for (let slide = 0; slide < SLIDES; slide++)
    PA.Player.prototype.moveCollide.call(climber, eye.x - pos.x, eye.y - T.hangEye - pos.y, eye.z - pos.z, false, moved);
  const shoulder = climber.shoulder(hand, { x: 0, y: 0, z: 0 }, pos.x, pos.y + T.hangEye, pos.z);
  Object.assign(pos, { x, y, z });
  return distance(shoulder, spot) <= TAKES_WITHIN;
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

const distance = (a: Point, b: Point) => Math.hypot(a.x - b.x, a.y - b.y, a.z - b.z);
