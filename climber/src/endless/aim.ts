import { clamp, distance } from "@/lib/math";
import { isOnFoot, otherHand, PA, type Point, type RigHand, type RigHold, type RigLedge, type RigPlayer } from "../climber/pa";
import type { HillClimber } from "./climber";
import { facing } from "./ground";
import { canLeanTo } from "./lean";

const T = PA.TUNE;

/** What is between the middles of two hands side by side, in metres: a palm, and a little air. */
const HANDS_APART = 0.12;
/** Both hands sent to one spot, the second goes to its own side of the first unless the other side is nearer by more than this. */
const OWN_SIDE = 0.1;
/** How far along a wall a hand goes past the other when it is sent there: any more wrings one of them off. And when both are flung out at it in the air. */
const CROSSES = { sent: 0.45, flung: 0.25 };
/** How far from where they look an edge may be to be the one they mean (see `offSight`). In the air, whatever can be had will do. */
const MEANT = 0.35;
/** Of an edge they mean, the hand may take a spot this far along from the one looked at, or on a stone this much higher or lower; else it cannot be had. */
const GIVE = { along: 0.3, up: 0.1 };
/** Looking at a face is looking at the edge over it: a spot above the line of sight is so much nearer to it than one as far to the side or below. */
const ABOVE = 0.33;
/** From the eye to the fingers; and nearer the eye than this is no nearer. */
const ARM = 1;
const AT_THE_EYE = 0.25;
/** The middle of a hand keeps so far from where an edge ends; edges with no more than such a gap between them are one. */
const END_MARGIN = 0.03;
const SAME_EDGE_GAP = 0.04;
/** An edge is felt along for a spot that will do in steps of this, and where that begins is halved down to a millimetre. */
const STEP = 0.05;
const HALVINGS = 6;
/** Further from them than this no hand gets; and on foot none goes lower. */
const FURTHEST = { across: 1.9, below: 2.2, above: 1.9 };
const TOO_LOW_ON_FOOT = 0.32;
/** Further round behind an edge than this, a shoulder is on the wrong side of it. */
const BEHIND = -0.3;
/** How far rock is made out; and nearer before the eye than this nothing is. */
const MADE_OUT = 6;
const IN_SIGHT = 0.05;

/** The line they look along: from where, which way, and as far as the rock it ends on. */
export type Sight = { from: Point; way: Point; right: Point; up: Point; end: number };
/** An edge, where along it they look, and how far off that is. */
export type Looked = { edge: RigLedge; at: number; off: number };

/** The spot for a hand that is nearest to where they look, on the edge they mean by it; nothing if that is out of reach. */
export function aimedHold(climber: HillClimber, hand: RigHand, sight = sightOf(climber)): RigHold | null {
  const edges = edgesAbout(climber, hand);
  const looked = edgesLookedAt(climber, sight, edges);
  if (!looked.length) return null;
  const meant = climber.makeHold(looked[0].edge, looked[0].at);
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

/** Of these edges the one they look at, whether or not a hand can have it. */
export const edgeMeant = (climber: HillClimber, sight: Sight, edges: RigLedge[]): Looked | null => edgesLookedAt(climber, sight, edges)[0] ?? null;

/** Those that could be meant, the likeliest first: nobody means what drawn rock hides. In the air that is all of them, even behind. */
function edgesLookedAt(climber: HillClimber, sight: Sight, edges: RigLedge[]): Looked[] {
  const isMeant = ({ off }: Looked) => isInAir(climber) || off <= MEANT;
  const looked = edges
    .flatMap((edge) => lookedAt(climber, sight, edge) ?? [])
    .filter(isMeant)
    .sort((a, b) => a.off - b.off);
  // Asking is slow, so those after the first that is seen are asked about only once a hand is to go there, in `takes`.
  const firstSeen = looked.findIndex(({ edge, at }) => !climber.hills.isHidden(sight.from, climber.makeHold(edge, at)));
  return firstSeen < 0 ? [] : looked.slice(firstSeen);
}

const isBeside = (spot: Point, meant: Point) => Math.hypot(spot.x - meant.x, spot.z - meant.z) <= GIVE.along && Math.abs(spot.y - meant.y) <= GIVE.up;
const isInAir = ({ mode, onGround }: RigPlayer) => (mode === "loco" && !onGround) || mode === "wallrun";

export function sightOf({ aim, eye, look, hills }: HillClimber): Sight {
  const from = aim.on ? aim : eye;
  return sightAlong(from, look, hills.seenAsFarAs(from, look, MADE_OUT));
}

/** As if they looked at a spot. */
export function sightOn(from: Point, spot: Point): Sight {
  const [to, end] = [minus(spot, from), distance(spot, from)];
  return sightAlong(from, { x: to.x / end, y: to.y / end, z: to.z / end }, end);
}

function sightAlong(from: Point, way: Point, end: number): Sight {
  const level = Math.hypot(way.x, way.z) || 1e-6;
  const right = { x: -way.z / level, y: 0, z: way.x / level };
  return { from, way, right, up: { x: -right.z * way.y, y: level, z: right.x * way.y }, end };
}

/** How far a spot is from the line of sight, which ends where it meets rock, in metres on that rock. What the line passes close
 * before the eye is nowhere near what is looked at beyond it, so a spot is made out to be further off the nearer it is, up to an arm's length. */
export function offSight({ from, way, right, up, end }: Sight, spot: Point): number {
  const to = minus(spot, from);
  const ahead = clamp(dot(to, way), 0, end);
  const rise = dot(to, up);
  const forNearness = Math.max(1, Math.min(end, ARM) / Math.max(ahead, AT_THE_EYE));
  return Math.hypot(dot(to, right), rise * (rise > 0 ? ABOVE : 1), dot(to, way) - ahead) * forNearness;
}

/** Where along an edge they look: where it passes straight over or under the line of sight, or nearly. Nothing if that is behind them, unless in the air: then abreast of them. */
function lookedAt(climber: HillClimber, sight: Sight, edge: RigLedge): Looked | null {
  const { from, way, right, up } = sight;
  const first = climber.makeHold(edge, edge.lo);
  const start = minus(first, from);
  const along = minus(climber.makeHold(edge, edge.lo + 1), first);
  const [across, rise] = [dot(along, right), dot(along, up)];
  const far = -(dot(start, right) * across + ABOVE ** 2 * dot(start, up) * rise) / (across * across + (ABOVE * rise) ** 2 + 1e-9);
  const isAhead = dot(start, way) + far * dot(along, way) >= IN_SIGHT;
  if (!isAhead && !isInAir(climber)) return null;
  const at = clamp(isAhead ? edge.lo + far : alongOf(edge, from), edge.lo, edge.hi);
  return { edge, at, off: offSight(sight, climber.makeHold(edge, at)) };
}

const alongOf = ({ alongZ }: RigLedge, { x, z }: Point) => (alongZ ? z : x);
const acrossOf = ({ alongZ }: RigLedge, { x, z }: Point) => (alongZ ? x : z);

/** The lowest an edge may be for a hand to go to it. */
export const lowestHold = (climber: RigPlayer): number => climber.eye.y - (isOnFoot(climber) ? TOO_LOW_ON_FOOT : FURTHEST.below);

/** How far from its shoulder a hand takes hold, with no other hand holding on; a little further in a leap. */
export function reachOf(climber: RigPlayer): number {
  if (isOnFoot(climber)) return T.groundReach;
  const { x, y, z } = climber.vel;
  return T.freeReach + (isInAir(climber) ? Math.min(0.12, Math.hypot(x, y, z) * 0.012) : 0);
}

const shoulderOf = (climber: RigPlayer, hand: RigHand) => climber.shoulder(hand, { x: 0, y: 0, z: 0 });

/** The edges a hand may come to, from the side they face. */
function edgesAbout(climber: HillClimber, hand: RigHand): RigLedge[] {
  const shoulder = shoulderOf(climber, hand);
  const { x, z } = otherHand(climber, hand).hold ?? shoulder;
  return climber.hills
    .ledgesNear(x, z, FURTHEST.across, [], lowestHold(climber), climber.eye.y + FURTHEST.above)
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
  const reach = reachOf(climber);
  const { nx, nz } = facing(edge);
  const facesIt = -(climber.fh.x * nx + climber.fh.z * nz);
  return (at) => {
    const hold = climber.makeHold(edge, at);
    const isInReach = held ? isClearOf(climber, hand, held, hold) : distance(hold, shoulder) <= reach;
    return (
      isInReach &&
      climber.gripSpotOK(hand, edge, hold.x, hold.z, shoulder, facesIt) &&
      (!held || canHoldBoth(climber, hand, hold)) &&
      !climber.hills.isHidden(sight.from, hold)
    );
  };
}

/** Whether a hand there has room beside the other, and is not too far past it. */
function isClearOf(climber: HillClimber, hand: RigHand, held: RigHold, { x, y, z, nx, nz }: RigHold): boolean {
  const crosses = isInAir(climber) ? CROSSES.flung : CROSSES.sent;
  return distance({ x, y, z }, held) >= HANDS_APART && climber.pastOther(hand, x, z, held, nx, nz) <= crosses;
}

/** Whether the body can be where both hands reach, the other staying where it is. */
function canHoldBoth(climber: HillClimber, hand: RigHand, hold: RigHold): boolean {
  if (climber.mode === "hang") return canLeanTo(climber, hand, hold);
  return climber.feasibleWith(hand, hold.x, hold.y, hold.z, hold.nx, hold.nz, otherHand(climber, hand));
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

const minus = (a: Point, b: Point): Point => ({ x: a.x - b.x, y: a.y - b.y, z: a.z - b.z });
const dot = (a: Point, b: Point) => a.x * b.x + a.y * b.y + a.z * b.z;
