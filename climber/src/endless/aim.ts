import { isOnFoot, PA, type Point, type RigHand, type RigHold, type RigLedge, type RigPlayer } from "../climber/pa";
import { facing } from "./ground";
import { canLeanTo } from "./lean";

const T = PA.TUNE;

/** Two hands side by side have this much between their middles, in metres: a palm, and a little air. */
const PALMS = 0.12;
/** Both hands sent to one spot, the second goes to its own side of the first unless the other side is nearer by more than this. */
const OWN_SIDE = 0.1;
/** How far along a wall a hand goes past the other. Any more wrings one of them off. */
const CROSSES = 0.45;
/** How far from where they look an edge may be to be the one they mean (see `offSight`). In the air, whatever can be had will do. */
const MEANT = 0.35;
/** Of an edge they mean, the hand may take a spot this far along from the one looked at, or on a stone this much higher or lower; else it cannot be had. */
const GIVE = { along: 0.3, up: 0.1 };
/** Looking at a face is looking at the edge over it: a spot above the line of sight is so much nearer to it than one as far to the side or below. */
const ABOVE = 0.5;
/** From the eye to the fingers. */
const ARM = 1;
/** So much of a palm keeps to an edge where it ends, and edges this near each other are one. */
const PALM = 0.03;
const JOINS = 0.04;
/** An edge is felt along for a spot that will do in steps of this, and where that begins is halved down to a millimetre. */
const STEP = 0.05;
const HALVINGS = 6;
/** Further from them than this no hand gets. */
const FURTHEST = { across: 1.9, below: 2.2, above: 1.9 };
/** Further round behind an edge than this, a shoulder is on the wrong side of it. */
const BEHIND = -0.3;
const TOO_LOW_ON_FOOT = 0.32;
/** Nearer before the eye than this is not in sight. */
const IN_SIGHT = 0.05;

/** The line they look along: from where, which way, and as far as the rock it ends on. */
export type Sight = { from: Point; way: Point; right: Point; up: Point; end: number };
/** An edge, the ends of what a hand can hold of it, where on it they look, and how far off that is. */
type Edge = { edge: RigLedge; low: number; high: number; at: number; off: number };

/** A body that can be told whether something drawn is between its eye and a spot on an edge. */
export type Seer = RigPlayer & { isHidden(spot: Point, edge: RigLedge): boolean };

/** The spot for a hand that is nearest to where they look, on the edge they mean by it; nothing if that is out of reach. */
export function aimedHold(climber: Seer, hand: RigHand, isPreview: boolean, sight = sightOf(climber)): RigHold | null {
  const takesAny = isInAir(climber);
  const edges = edgesInSight(climber, hand, sight).filter(({ off }) => takesAny || off < MEANT);
  const first = edges.findIndex(({ edge, at }) => !climber.isHidden(pointOn(climber, edge, at), edge));
  if (first < 0) return null;
  const meant = pointOn(climber, edges[first].edge, edges[first].at);
  let best: RigHold | null = null;
  let least = Infinity;
  for (const { edge, low, high, at, off } of edges.slice(first)) {
    if (off >= least) break;
    const way = climber.ownWay(hand, edge);
    const spot = nearestAlong(at, low, high, takesAny ? FURTHEST.across : GIVE.along, way, takes(climber, hand, edge, isPreview));
    if (spot === null || offSight(sight, pointOn(climber, edge, spot)) >= least) continue;
    if (!takesAny && !isBeside(pointOn(climber, edge, spot), meant)) continue;
    least = offSight(sight, pointOn(climber, edge, spot));
    best = climber.makeHold(edge, spot);
  }
  return best;
}

const isBeside = (spot: Point, meant: Point) => Math.hypot(spot.x - meant.x, spot.z - meant.z) <= GIVE.along && Math.abs(spot.y - meant.y) <= GIVE.up;
const isInAir = (climber: RigPlayer) => (climber.mode === "loco" && !climber.onGround) || climber.mode === "wallrun";
const otherHold = ({ hands }: RigPlayer, { side }: RigHand) => hands[side < 0 ? 1 : 0].hold;

export function sightOf({ aim, eye, look, world }: RigPlayer): Sight {
  const from = aim.on ? aim : eye;
  const met = world.raycast(from.x, from.y, from.z, look.x * 6, look.y * 6, look.z * 6);
  return sightAlong(from, look, met <= 1 ? met * 6 : Infinity);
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

/** How far a spot is from the line of sight, which ends where it meets rock, in metres on that rock: what the line passes close to
 * the eye is nowhere near what is looked at beyond. Further than an arm's length it makes no more of that. */
export function offSight({ from, way, right, up, end }: Sight, spot: Point): number {
  const to = minus(spot, from);
  const ahead = Math.min(end, Math.max(0, dot(to, way)));
  const rise = dot(to, up);
  const passedBy = Math.max(1, Math.min(end, ARM) / Math.max(ahead, 0.25));
  return Math.hypot(dot(to, right), rise * (rise > 0 ? ABOVE : 1), dot(to, way) - ahead) * passedBy;
}

/** The lowest an edge may be for a hand to go to it. */
export const lowestHold = (climber: RigPlayer): number => climber.eye.y - (isOnFoot(climber) ? TOO_LOW_ON_FOOT : FURTHEST.below);

/** How far from its shoulder a hand takes hold, with no other hand holding on; a little further in a leap. */
export function reachOf(climber: RigPlayer): number {
  if (isOnFoot(climber)) return T.groundReach;
  const { x, y, z } = climber.vel;
  return T.freeReach + (isInAir(climber) ? Math.min(0.12, Math.hypot(x, y, z) * 0.012) : 0);
}

/** The edges a hand may come to, the nearest to where they look first. In the air, those behind them too. */
function edgesInSight(climber: RigPlayer, hand: RigHand, sight: Sight): Edge[] {
  const shoulder = shoulderOf(climber, hand);
  const { x, z } = otherHold(climber, hand) ?? shoulder;
  const near = climber.world
    .ledgesNear(x, z, FURTHEST.across, [], lowestHold(climber), climber.eye.y + FURTHEST.above)
    .filter(({ alongZ, e, nx, nz }) => (alongZ ? (shoulder.x - e) * nx : (shoulder.z - e) * nz) > BEHIND);
  const edges = near.flatMap((edge): Edge[] => {
    const middle = edge.alongZ ? shoulder.z : shoulder.x;
    const looked = lookedAt(climber, edge, sight) ?? (isInAir(climber) ? middle : null);
    if (looked === null) return [];
    const [low, high] = [edge.lo + palmAt(climber, edge, near, edge.lo, -1), edge.hi - palmAt(climber, edge, near, edge.hi, 1)];
    const at = clamp(clamp(looked, middle - FURTHEST.across, middle + FURTHEST.across), low, high);
    return [{ edge, low, high, at, off: offSight(sight, pointOn(climber, edge, at)) }];
  });
  return edges.sort((a, b) => a.off - b.off);
}

const shoulderOf = (climber: RigPlayer, hand: RigHand) => climber.shoulder(hand, { x: 0, y: 0, z: 0 });

/** How far a hand keeps from an end of an edge: not at all where another edge goes on from there. */
function palmAt(climber: RigPlayer, edge: RigLedge, edges: RigLedge[], end: number, way: number): number {
  const past = pointOn(climber, edge, end + way * JOINS);
  const along = edge.alongZ ? past.z : past.x;
  const goesOn = edges.some(
    (next) =>
      next !== edge && next.nx === edge.nx && next.nz === edge.nz && Math.abs(next.y - past.y) < JOINS &&
      distance(past, pointOn(climber, next, clamp(along, next.lo, next.hi))) < JOINS,
  );
  return goesOn ? 0 : Math.min(PALM, (edge.hi - edge.lo) / 2);
}

/** Where along an edge they look: where it passes straight over or under the line of sight, or nearly; nothing if that is behind them. */
export function lookedAt(climber: RigPlayer, edge: RigLedge, { from, way, right, up }: Sight): number | null {
  const start = minus(pointOn(climber, edge, edge.lo), from);
  const along = minus(pointOn(climber, edge, edge.lo + 1), pointOn(climber, edge, edge.lo));
  const [across, rise] = [dot(along, right), dot(along, up)];
  const at = -(dot(start, right) * across + ABOVE ** 2 * dot(start, up) * rise) / (across * across + (ABOVE * rise) ** 2 + 1e-9);
  return dot(start, way) + at * dot(along, way) < IN_SIGHT ? null : edge.lo + at;
}

/** Whether a hand can take a spot on an edge: what is quickest to tell comes first. */
function takes(climber: Seer, hand: RigHand, edge: RigLedge, isPreview: boolean): (at: number) => boolean {
  const other = climber.hands[hand.side < 0 ? 1 : 0];
  const { hn, fh } = climber;
  const hangs = climber.mode === "hang";
  const { nx, nz } = facing(edge);
  const square = hangs ? hn.x * nx + hn.z * nz : -(fh.x * nx + fh.z * nz);
  const reach = reachOf(climber);
  const shoulder = shoulderOf(climber, hand);
  const isClear = ({ x, y, z }: Point, held: RigHold) =>
    distance({ x, y, z }, held) >= PALMS && climber.pastOther(hand, x, z, held, edge.nx, edge.nz) <= CROSSES && climber.feasibleWith(hand, x, y, z, edge.nx, edge.nz, other);
  return (at) => {
    const spot = pointOn(climber, edge, at);
    if (other.hold ? !isClear(spot, other.hold) : distance(spot, shoulder) > reach) return false;
    return climber.gripSpotOK(hand, edge, spot.x, spot.z, shoulder, square, isPreview) && (!hangs || canLeanTo(climber, hand, spot)) && !climber.isHidden(spot, edge);
  };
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

export const pointOn = (climber: RigPlayer, edge: RigLedge, at: number): Point => ({ x: climber.edgeX(edge, at), y: edge.y, z: climber.edgeZ(edge, at) });
const clamp = (v: number, low: number, high: number) => Math.min(high, Math.max(low, v));
const minus = (a: Point, b: Point): Point => ({ x: a.x - b.x, y: a.y - b.y, z: a.z - b.z });
const dot = (a: Point, b: Point) => a.x * b.x + a.y * b.y + a.z * b.z;
export const distance = (a: Point, b: Point) => Math.hypot(a.x - b.x, a.y - b.y, a.z - b.z);
