import { clamp, distance } from "@/lib/math";
import { isOnFoot, otherHand, PA, type Point, type RigHand, type RigHold, type RigLedge, type RigPlayer } from "../climber/pa";
import type { HillClimber } from "./climber";
import { facing } from "./ground";
import { canLeanTo } from "./lean";
import { acrossOf, alongOf, edgesLookedAt, holdInSight, isInAir, lowestHold, offSight, sightOf, type Looked, type Sight } from "./sight";

const T = PA.TUNE;

/** What is between the middles of two hands side by side, in metres: a palm, and a little air. */
const HANDS_APART = 0.12;
/** Both hands sent to one spot, the second goes to its own side of the first unless the other side is nearer by more than this. */
const OWN_SIDE = 0.1;
/** How far along a wall a hand goes past the other when it is sent there: any more wrings one of them off. And when both are flung out at it in the air. */
const CROSSES = { sent: 0.45, flung: 0.25 };
/** Of an edge they mean, the hand may take a spot this far along from the one looked at, or on a stone this much higher or lower; else it cannot be had. */
const GIVE = { along: 0.3, up: 0.1 };
/** The middle of a hand keeps so far from where an edge ends; edges with no more than such a gap between them are one. */
const END_MARGIN = 0.03;
const SAME_EDGE_GAP = 0.04;
/** An edge is felt along for a spot that will do in steps of this, and where that begins is halved down to a millimetre. */
const STEP = 0.05;
const HALVINGS = 6;
/** Further from them than this no hand gets. */
const FURTHEST = { across: 1.9, below: 2.2, above: 1.9 };
/** As far from its shoulder as a hand of somebody who stands gets, on their toes: what is further slips from it. */
const STANDING_REACH = 0.95;
/** Further round behind an edge than this, a shoulder is on the wrong side of it. */
const BEHIND = -0.3;

/** The spot for a hand that is nearest to where they look, on the edge they mean by it; nothing if that is out of reach, whatever else is at hand. */
export function aimedHold(climber: HillClimber, hand: RigHand, sight = sightOf(climber)): RigHold | null {
  const edges = edgesAbout(climber, hand);
  const looked = edgesLookedAt(climber, sight, edges, isInAir(climber) ? Infinity : undefined); // in the air, whatever can be had will do
  if (!looked.length) return null;
  const meant = holdInSight(climber, sight) ?? climber.makeHold(looked[0].edge, looked[0].at);
  let best: RigHold | null = null;
  let least = Infinity;
  for (const { edge, at, off } of looked) {
    if (off >= least) break;
    const hold = nearestOn(climber, hand, sight, { edge, at, off }, edges);
    if (!hold || offSight(sight, hold) >= least || !(isInAir(climber) || isBeside(hold, meant))) continue;
    least = offSight(sight, hold);
    best = hold;
  }
  return best;
}

const isBeside = (spot: Point, meant: Point) => Math.hypot(spot.x - meant.x, spot.z - meant.z) <= GIVE.along && Math.abs(spot.y - meant.y) <= GIVE.up;

/** How far from its shoulder a hand takes hold, with no other hand holding on; a little further in a leap. */
function reachOf(climber: RigPlayer): number {
  if (isOnFoot(climber)) return STANDING_REACH;
  const { x, y, z } = climber.vel;
  return T.freeReach + (isInAir(climber) ? Math.min(0.12, Math.hypot(x, y, z) * 0.012) : 0);
}

const shoulderOf = (climber: RigPlayer, hand: RigHand) => climber.shoulder(hand, { x: 0, y: 0, z: 0 });

/** Whether a hand gets as far as a spot, leaning if the other hand holds on. */
export function isInReach(climber: HillClimber, hand: RigHand, hold: RigHold): boolean {
  const other = otherHand(climber, hand);
  if (!other.hold) return distance(hold, shoulderOf(climber, hand)) <= reachOf(climber);
  return climber.mode === "hang" ? canLeanTo(climber, hand, hold) : climber.feasibleWith(hand, hold.x, hold.y, hold.z, hold.nx, hold.nz, other);
}

/** The edges a hand may come to, from the side they face. */
function edgesAbout(climber: HillClimber, hand: RigHand): RigLedge[] {
  const shoulder = shoulderOf(climber, hand);
  const { x, z } = otherHand(climber, hand).hold ?? shoulder;
  return climber.hills
    .ledgesNear(x, z, FURTHEST.across, [], Math.max(lowestHold(climber), climber.eye.y - FURTHEST.below), climber.eye.y + FURTHEST.above)
    .filter((edge) => (acrossOf(edge, shoulder) - edge.e) * (edge.nx + edge.nz) > BEHIND);
}

/** The hold on an edge nearest to where along it they look. */
function nearestOn(climber: HillClimber, hand: RigHand, sight: Sight, { edge, at }: Looked, edges: RigLedge[]): RigHold | null {
  const middle = alongOf(edge, climber.eye);
  const [low, high] = [edge.lo + marginAt(climber, edge, edges, edge.lo, -1), edge.hi - marginAt(climber, edge, edges, edge.hi, 1)];
  const from = clamp(clamp(at, middle - FURTHEST.across, middle + FURTHEST.across), low, high);
  const most = isInAir(climber) ? FURTHEST.across : GIVE.along;
  const spot = nearestAlong(from, low, high, most, climber.ownWay(hand, edge), takes(climber, hand, sight, edge));
  return spot === null ? null : climber.makeHold(edge, spot);
}

/** How far a hand keeps from an end of an edge: not at all where another edge goes on from there. */
function marginAt(climber: HillClimber, edge: RigLedge, edges: RigLedge[], end: number, way: number): number {
  const past = climber.makeHold(edge, end + way * SAME_EDGE_GAP);
  const goesOn = (next: RigLedge) =>
    next !== edge &&
    next.nx === edge.nx &&
    next.nz === edge.nz &&
    Math.abs(next.y - past.y) < SAME_EDGE_GAP &&
    distance(past, climber.makeHold(next, clamp(alongOf(edge, past), next.lo, next.hi))) < SAME_EDGE_GAP;
  return edges.some(goesOn) ? 0 : Math.min(END_MARGIN, (edge.hi - edge.lo) / 2);
}

/** Whether a hand can take a spot on an edge: what is quickest to tell comes first. */
function takes(climber: HillClimber, hand: RigHand, sight: Sight, edge: RigLedge): (at: number) => boolean {
  const held = otherHand(climber, hand).hold;
  const shoulder = shoulderOf(climber, hand);
  const { nx, nz } = facing(edge);
  const facesIt = -(climber.fh.x * nx + climber.fh.z * nz);
  return (at) => {
    const hold = climber.makeHold(edge, at);
    return (
      (!held || isClearOf(climber, hand, held, hold)) &&
      climber.gripSpotOK(hand, edge, hold.x, hold.z, shoulder, facesIt) &&
      isInReach(climber, hand, hold) &&
      !climber.hills.isHidden(sight.from, hold)
    );
  };
}

/** Whether a hand there has room beside the other, and is not too far past it. */
function isClearOf(climber: HillClimber, hand: RigHand, held: RigHold, { x, y, z, nx, nz }: RigHold): boolean {
  const crosses = isInAir(climber) ? CROSSES.flung : CROSSES.sent;
  return distance({ x, y, z }, held) >= HANDS_APART && climber.pastOther(hand, x, z, held, nx, nz) <= crosses;
}

/** The spot nearest to `at` that will do, no further than `most` from it, between two ends; of two about as near, the one on the hand's own side. */
function nearestAlong(at: number, low: number, high: number, most: number, ownWay: number, canTake: (at: number) => boolean): number | null {
  if (canTake(at)) return at;
  const first = (way: number, far: number) => firstThatWillDo((off) => canTake(at + way * off), Math.min(far, way > 0 ? high - at : at - low));
  const own = first(ownWay, most);
  const across = first(-ownWay, own === null ? most : own - OWN_SIDE);
  if (across !== null) return at - ownWay * across;
  return own === null ? null : at + ownWay * own;
}

/** How far to go for something to hold that does not hold at nothing; no further than `most`. */
function firstThatWillDo(holds: (off: number) => boolean, most: number): number | null {
  for (let near = 0; near < most; near += STEP) {
    let far = Math.min(near + STEP, most);
    if (!holds(far)) continue;
    for (let halving = 0, short = near; halving < HALVINGS; halving++) {
      const middle = (short + far) / 2;
      if (holds(middle)) far = middle;
      else short = middle;
    }
    return far;
  }
  return null;
}
