import type { Point, RigHold } from "../climber/pa";
import { facing, type Cast, type Ground } from "./ground";

/** A spot on an edge as it is drawn. `at`: how far along it is from the hold, on the level; `rise`: how much its top goes up for each metre in from there;
 * `swell`: how much its face comes out for each metre down. */
export type EdgeSpot = Point & { at: number; rise: number; swell: number };
/** An edge about a hold, two spots on it or more, from its left to its right as one faces it, and which way it looks out, on the level. Where none was felt it is made out to be level. */
export type DrawnEdge = { spots: EdgeSpot[]; nx: number; nz: number; isFelt: boolean };
/** What room there is for a hand at a spot. `tops`: how much higher the top is than the edge at each of `DEPTHS`; `deep`: how far in there is room for fingers on it,
 * as far as they go; `drop`: how far down there is room for a hand before it. */
export type Room = { tops: number[]; deep: number; drop: number };

/** An edge is felt along in such steps, so far to either side: a hand may be that much to one side of its hold. In metres, as all here. */
const STEP = 0.012;
const SIDE = 7 * STEP;
/** A hold may be this far from where its edge is drawn; the next spot along an edge is no further than `KINK` from where it was going. */
const ASTRAY = 0.05;
const KINK = 0.014;
/** Of the first step along an edge it is not known yet how steeply it goes. */
const SETS_OUT = 0.03;
/** Where a hold is at the very end of an edge, that begins a little to one side. */
const BESIDE = [0, 0.015, -0.015, 0.03, -0.03];
/** The edges of stones within other stones are not seen: an edge is come at from so far before it and over it. */
const FROM = { before: 0.16, over: 0.06 };
/** The top and the face are felt so far from where they meet, and again further off; the top as far in as fingers go. */
const CLOSE = 0.008;
const FURTHER = 0.028;
const FINGERS = 0.1;
export const DEPTHS = [0, CLOSE, FURTHER, 0.05, 0.075, FINGERS];
/** What slopes by more than this, as rise over run, is not what it was taken for; and a top and a face that are this near to one slope do not meet in an edge. */
const STEEPEST = 1.5;
const ONE_SLOPE = 0.3;
/** Corners cut off by more than this are seen to be. */
const CUT = 0.002;
/** How high over the top something must be to stop fingers. */
const OVER_TOP = 0.02;
/** How far under an edge a hand hangs, and how far before it that is felt for. */
const UNDER = 0.17;
const BEFORE = 0.035;

/** As far to either side of a spot is an edge told of that is felt nowhere else; and of one that is not felt at all. */
const NUB = 0.01;
const UNFELT = 0.055;
/** All that is felt for about a hold is within this. */
const ABOUT = 0.3;

/** Seen from the side: how far out from the hold, and how high. */
type Corner = { out: number; y: number };
type Side = Corner & { rise: number; swell: number };
type Find = (ray: Slice, guess: Corner, most: number) => Side | null;

/** The edge a hold is on, felt for on what is drawn; or the brow of the rock there, if that has no edge. */
export function drawnEdge(ground: Ground, hold: RigHold): DrawnEdge {
  const { nx, nz } = facing(hold.L);
  const cast = ground.skin.near(hold, ABOUT);
  const spotAt = (at: number, { out, y, rise, swell }: Side): EdgeSpot => ({ x: hold.x + nz * at + nx * out, y, z: hold.z - nx * at + nz * out, at, rise, swell });
  const sideAt = (at: number) => slice(cast, spotAt(at, LEVEL), nx, nz);
  const levelAbout = ({ at, x, y, z }: EdgeSpot, half: number) => [-half, half].map((off) => ({ x: x + nz * off, y, z: z - nx * off, at: at + off, rise: 0, swell: 0 }));

  const spots = edgeAlong(sideAt, hold.y).map(({ at, side }) => spotAt(at, side));
  if (spots.length > 1) return { spots, nx, nz, isFelt: true };
  const [felt] = spots;
  if (felt) return { spots: levelAbout(felt, NUB).map((spot) => ({ ...spot, rise: felt.rise, swell: felt.swell })), nx, nz, isFelt: true };
  const half = Math.min(UNFELT, (hold.L.hi - hold.L.lo) / 2);
  return { spots: levelAbout(spotAt(0, { ...LEVEL, y: hold.y }), half), nx, nz, isFelt: false };
}
const LEVEL: Side = { out: 0, y: 0, rise: 0, swell: 0 };

/** What room there is for a hand at each spot of an edge. */
export function roomAlong(ground: Ground, { spots, nx, nz, isFelt }: DrawnEdge): Room[] {
  if (!isFelt) return spots.map(() => ({ tops: DEPTHS.map(() => 0), deep: FINGERS, drop: UNDER }));
  const cast = ground.skin.near(spots[spots.length >> 1], ABOUT);
  return spots.map((spot) => roomAt(slice(cast, spot, nx, nz), { ...spot, out: 0 }));
}

/** How an edge goes, from left to right, by slices across it. */
type Felt = { at: number; side: Side };
function edgeAlong(sideAt: (at: number) => Slice, y: number): Felt[] {
  for (const at of BESIDE) {
    const first = cornerNear(sideAt(at), { out: 0, y }, ASTRAY);
    if (first) return onBothSides(sideAt, { at, side: first }, cornerNear);
  }
  const brow = browNear(sideAt(0), { out: 0, y }, FROM.before);
  return brow ? onBothSides(sideAt, { at: 0, side: brow }, browNear) : [];
}

function onBothSides(sideAt: (at: number) => Slice, first: Felt, find: Find): Felt[] {
  const onward = (way: number) => {
    const found: Felt[] = [];
    let [was, is] = [first.side, first.side];
    for (let at = first.at + way * STEP; Math.abs(at) <= SIDE + 1e-6; at += way * STEP) {
      const going = { out: 2 * is.out - was.out, y: 2 * is.y - was.y };
      const side = find(sideAt(at), going, was === is ? SETS_OUT : KINK);
      if (!side) break;
      found.push({ at, side });
      [was, is] = [is, side];
    }
    return found;
  };
  return [...onward(-1).reverse(), first, ...onward(1)];
}

/** Rays within one upright slice across an edge: from a spot so far out and so high, along a way; gives how far they get, or nothing if they meet nothing. */
type Slice = (from: Corner, out: number, up: number) => number | null;
function slice(cast: Cast, { x, z }: { x: number; z: number }, nx: number, nz: number): Slice {
  return (from, out, up) => {
    const open = cast(x + nx * from.out, from.y, z + nz * from.out, nx * out, up, nz * out);
    return open < 1 ? open * Math.hypot(out, up) : null;
  };
}

/** How far out the face is at a height, and how high the top is so far out, no further than `most` behind or under a corner. */
function faceAt(ray: Slice, y: number, { out }: Corner, most: number): number | null {
  const far = ray({ out: out + FROM.before, y }, -FROM.before - most, 0);
  return far === null ? null : out + FROM.before - far;
}
function topAt(ray: Slice, out: number, { y }: Corner, most: number): number | null {
  const far = ray({ out, y: y + FROM.over }, 0, -FROM.over - most);
  return far === null ? null : y + FROM.over - far;
}

function slopeOf(close: number, far: number | null, apart = FURTHER - CLOSE): number {
  const by = far === null ? 0 : (far - close) / apart;
  return Math.abs(by) > STEEPEST ? 0 : by;
}

/** Where a top and a face meet, no further than `most` from where that is looked for. */
function cornerNear(ray: Slice, guess: Corner, most: number): Side | null {
  let near = guess;
  let level = 0;
  for (const below of [CLOSE * 2, CLOSE, CLOSE]) {
    level = near.y - below;
    const out = faceAt(ray, level, near, most);
    const y = out === null ? null : topAt(ray, out - below, near, most);
    if (out === null || y === null) return null;
    near = { out, y };
  }
  const { out: face, y: top } = near;
  const swell = slopeOf(face, faceAt(ray, level + CLOSE - FURTHER, near, FURTHER * STEEPEST));
  const rise = slopeOf(top, topAt(ray, face - FURTHER, near, FURTHER * STEEPEST));
  if (1 - swell * rise < ONE_SLOPE) return null;
  // where the two lines cross
  const out = (face + swell * (level - top - rise * (face - CLOSE))) / (1 - swell * rise);
  const corner = onSurface(ray, { out, y: top + rise * (face - CLOSE - out) });
  return isNear(corner, guess, most) ? { ...corner, rise, swell } : null;
}

const isNear = (corner: Corner, guess: Corner, most: number) => Math.hypot(corner.out - guess.out, corner.y - guess.y) <= most;

/** A corner that is cut off is where the cut is. */
function onSurface(ray: Slice, corner: Corner): Corner {
  const off = CLOSE * 1.5;
  const far = ray({ out: corner.out + off, y: corner.y + off }, -2 * off, -2 * off);
  const cut = far === null ? 0 : far / Math.SQRT2 - off;
  return cut > CUT ? { out: corner.out - cut, y: corner.y - cut } : corner;
}

/** Where rock that has no edge is first met on the way in and down to a spot. */
function browNear(ray: Slice, guess: Corner, most: number): Side | null {
  const { over } = FROM;
  const far = ray({ out: guess.out + over, y: guess.y + over }, -over - most, -over - most);
  if (far === null) return null;
  const in_ = over - far / Math.SQRT2;
  const brow = { out: guess.out + in_, y: guess.y + in_ };
  if (!isNear(brow, guess, most)) return null;
  const rise = slopeOf(brow.y, topAt(ray, brow.out - FURTHER, brow, FURTHER), FURTHER);
  const swell = slopeOf(brow.out, faceAt(ray, brow.y - FURTHER, brow, FURTHER), FURTHER);
  return { ...brow, rise, swell };
}

/** What room there is on top of an edge for fingers, and how high that is; and under it for a hand. */
function roomAt(ray: Slice, { out, y, rise, swell }: Side): Room {
  const along = ray({ out, y: y + OVER_TOP }, -FINGERS, rise * FINGERS);
  const deep = along === null ? FINGERS : along / Math.hypot(1, rise);
  const drop = ray({ out: out + BEFORE, y }, Math.max(0, swell) * UNDER, -UNDER) ?? UNDER;
  const tops = [0];
  for (const depth of DEPTHS.slice(1)) {
    const going = y + rise * depth;
    tops.push((depth < deep ? topAt(ray, out - depth, { out, y: going }, FINGERS) ?? going - FINGERS : going) - y);
  }
  return { tops, deep, drop };
}
