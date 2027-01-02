import { clamp, distance } from "@/lib/math";
import { isOnFoot, PA, type Point, type RigHold, type RigLedge, type RigPlayer } from "../climber/pa";
import type { HillClimber } from "./climber";
import { facing } from "./ground";

/** How far from where they look an edge may be to be the one they mean (see `offSight`). */
const MEANT = 0.35;
/** An edge so near the eye that a hand may get to it, and no further off the line of sight than this, is meant rather than one far behind it. */
const AT_HAND = { away: 2, off: 0.08 };
/** Looking at a face is looking at the edge over it: a spot above the line of sight is so much nearer to it than one as far to the side or below. */
const ABOVE = 0.33;
/** From the eye to the fingers; and nearer the eye than this is no nearer. */
const ARM = 1;
const AT_THE_EYE = 0.25;
/** How far rock is made out; and nearer before the eye than this nothing is. */
const MADE_OUT = 6;
const IN_SIGHT = 0.05;
/** On foot no hand goes further under the eye than arms can press down from. */
const TOO_LOW_ON_FOOT = PA.TUNE.liftMax;
/** Edges are felt for along the line of sight, a stride at a time. */
const STRIDE = 1;

/** The line they look along: from where, which way, and as far as the rock it ends on. */
export type Sight = { from: Point; way: Point; right: Point; up: Point; end: number };
/** An edge, where along it they look, and how far off that is. */
export type Looked = { edge: RigLedge; at: number; off: number };

/** The hold they look at, near or far, whether or not a hand can have it; nothing if none is in plain sight. */
export function holdInSight(climber: HillClimber, sight = sightOf(climber)): RigHold | null {
  const looked = edgesLookedAt(climber, sight, edgesAlong(climber, sight));
  const spots = looked.map(({ edge, at, off }) => ({ hold: climber.makeHold(edge, at), off }));
  const isAtHand = ({ hold, off }: (typeof spots)[0]) =>
    off <= AT_HAND.off && distance(hold, sight.from) <= AT_HAND.away && !climber.hills.isHidden(sight.from, hold);
  return (spots.find(isAtHand) ?? spots[0])?.hold ?? null;
}

/** The edges near the line of sight, as far as it goes, that face the eye and are not too low for hands. */
function edgesAlong(climber: HillClimber, { from, way, end }: Sight): RigLedge[] {
  const [beside, above] = [MEANT, MEANT / ABOVE]; // as far as `offSight` lets them be
  const edges = new Set<RigLedge>();
  for (let along = STRIDE / 2; along < Math.min(end, MADE_OUT) + STRIDE / 2; along += STRIDE) {
    const [x, y, z] = [from.x + way.x * along, from.y + way.y * along, from.z + way.z * along];
    const low = Math.max(lowestHold(climber), y - STRIDE / 2 - beside);
    for (const edge of climber.hills.ledgesNear(x, z, STRIDE / 2 + beside, near, low, y + STRIDE / 2 + above)) edges.add(edge);
  }
  return [...edges].filter((edge) => facesEye(edge, climber.makeHold(edge, edge.lo), from));
}
const near: RigLedge[] = [];

function facesEye(edge: RigLedge, { x, z }: Point, eye: Point): boolean {
  const { nx, nz } = facing(edge);
  return (eye.x - x) * nx + (eye.z - z) * nz > 0;
}

/** Those of these edges that they may mean by where they look, no further off than this, the likeliest first: nobody means what drawn rock hides. */
export function edgesLookedAt(climber: HillClimber, sight: Sight, edges: RigLedge[], within = MEANT): Looked[] {
  const looked = edges
    .flatMap((edge) => lookedAt(climber, sight, edge) ?? [])
    .filter(({ off }) => off <= within)
    .sort((a, b) => a.off - b.off);
  // Asking is slow, so those after the first that is seen are asked about only when it matters.
  const firstSeen = looked.findIndex(({ edge, at }) => !climber.hills.isHidden(sight.from, climber.makeHold(edge, at)));
  return firstSeen < 0 ? [] : looked.slice(firstSeen);
}

export const isInAir = ({ mode, onGround }: RigPlayer) => (mode === "loco" && !onGround) || mode === "wallrun";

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

export const alongOf = ({ alongZ }: RigLedge, { x, z }: Point) => (alongZ ? z : x);
export const acrossOf = ({ alongZ }: RigLedge, { x, z }: Point) => (alongZ ? x : z);

/** The lowest an edge may be for a hand to go to it, however near. */
export const lowestHold = (climber: RigPlayer): number => (isOnFoot(climber) ? climber.eye.y - TOO_LOW_ON_FOOT : -Infinity);

const minus = (a: Point, b: Point): Point => ({ x: a.x - b.x, y: a.y - b.y, z: a.z - b.z });
const dot = (a: Point, b: Point) => a.x * b.x + a.y * b.y + a.z * b.z;
