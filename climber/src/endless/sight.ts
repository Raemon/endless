import { clamp, distance } from "@/lib/math";
import { isOnFoot, type Point, type RigHold, type RigLedge, type RigPlayer } from "../climber/pa";
import type { HillClimber } from "./climber";
import { facing } from "./ground";

/** How far from where they look an edge may be to be the one they mean (see `offSight`). In the air, whatever can be had will do. */
const MEANT = 0.35;
/** Looking at a face is looking at the edge over it: a spot above the line of sight is so much nearer to it than one as far to the side or below. */
const ABOVE = 0.33;
/** From the eye to the fingers; and nearer the eye than this is no nearer. */
const ARM = 1;
const AT_THE_EYE = 0.25;
/** How far rock is made out; and nearer before the eye than this nothing is. */
const MADE_OUT = 6;
const IN_SIGHT = 0.05;
/** On foot no hand goes further under the eye than this. */
const TOO_LOW_ON_FOOT = 0.32;
/** Edges are felt for along the line of sight, a stride at a time. */
const STRIDE = 1;
/** An edge is seen by a spot just clear of it, out from it and over it. */
const CLEAR = { out: 0.03, over: 0.02 };

/** The line they look along: from where, which way, and as far as the rock it ends on. */
export type Sight = { from: Point; way: Point; right: Point; up: Point; end: number };
/** An edge, where along it they look, and how far off that is. */
export type Looked = { edge: RigLedge; at: number; off: number };

/** The hold they look at, whether or not a hand can have it; nothing if none is in plain sight. */
export function holdInSight(climber: HillClimber, sight = sightOf(climber)): RigHold | null {
  for (const { edge, at } of edgesMeant(climber, sight, edgesAlong(climber, sight))) {
    const hold = climber.makeHold(edge, at);
    if (isInPlainSight(climber, sight.from, hold)) return hold;
  }
  return null;
}

/** The edges near the line of sight, as far as it goes, that are not too low for hands. */
function edgesAlong(climber: HillClimber, { from, way, end }: Sight): RigLedge[] {
  const [beside, above] = [MEANT, MEANT / ABOVE]; // as far as `offSight` lets them be
  const edges = new Set<RigLedge>();
  for (let along = STRIDE / 2; along < Math.min(end, MADE_OUT) + STRIDE / 2; along += STRIDE) {
    const [x, y, z] = [from.x + way.x * along, from.y + way.y * along, from.z + way.z * along];
    const low = Math.max(lowestHold(climber), y - STRIDE / 2 - beside);
    for (const edge of climber.hills.ledgesNear(x, z, STRIDE / 2 + beside, near, low, y + STRIDE / 2 + above)) edges.add(edge);
  }
  return [...edges];
}
const near: RigLedge[] = [];

/** Whether a hold faces the eye, with nothing between. */
function isInPlainSight({ hills }: HillClimber, eye: Point, { x, y, z, L }: RigHold): boolean {
  const { nx, nz } = facing(L);
  if ((eye.x - x) * nx + (eye.z - z) * nz < CLEAR.out) return false;
  const { way, end } = sightOn(eye, { x: x + nx * CLEAR.out, y: y + CLEAR.over, z: z + nz * CLEAR.out });
  return hills.seenAsFarAs(eye, way, end) >= end;
}

/** Those of these edges that they may mean by where they look, whether or not a hand can have them, the likeliest first. */
export const edgesMeant = (climber: HillClimber, sight: Sight, edges: RigLedge[]): Looked[] =>
  edgesLookedAt(climber, sight, edges).filter(({ off }) => off <= MEANT);

/** All of them, those nearest to where they look first. */
export const edgesLookedAt = (climber: HillClimber, sight: Sight, edges: RigLedge[]): Looked[] =>
  edges.flatMap((edge) => lookedAt(climber, sight, edge) ?? []).sort((a, b) => a.off - b.off);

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
