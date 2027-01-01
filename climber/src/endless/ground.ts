import { Faces, type RunFace } from "./faces";
import { SLACK } from "../climber/blockClimber";
import { PA, type Point, type RigBox, type RigHold, type RigLedge } from "../climber/pa";

/** How high the open ground is under (x, z), for a body whose feet are at y. */
export type Floor = (x: number, z: number, y: number) => number;

/** A box as the rig's hash keeps it; `ledgesAt` says which state of the world its ledges were worked out for. */
type Kept = RigBox & { st: number; slant: number; crimp?: boolean; rough?: boolean; isSlat?: boolean; isGone?: boolean; sides?: number; ledges?: RigLedge[]; ledgesAt?: number };
type Cells = Pick<Map<number, RigBox[]>, "get">;
type Hash = { grid: Cells; _insert(b: RigBox): void; _unindex(b: RigBox): void };
/** What a box is, as the generator numbers them. */
const HOW = { ROUGH: 0, SLAT: 8, HANDS_AND_FEET: 2, SMOOTH: 3, ROCK: 4, CRIMP: 5, FACE: 6, PIERCED: 7 };
/** How far a stone's face is turned from the side its edge is held from, in radians: crags.rs counts it in twentieths, 32 for none. */
const slantOf = (how: number) => (how < 128 ? 0 : (Math.floor(how / 128) - 32) / 20);
const slantOn = (edge: RigLedge): number => (edge.box as Kept).slant;
/** Which way the stone of an edge really faces. */
export function facing(edge: RigLedge): { nx: number; nz: number } {
  const [cos, sin] = [Math.cos(slantOn(edge)), Math.sin(slantOn(edge))];
  return { nx: edge.nx * cos - edge.nz * sin, nz: edge.nx * sin + edge.nz * cos };
}
/** How far off the line `e` of its box the edge of a stone that lies askew is at a spot along it, toward +x or +z: nothing at the middle, and as much one way at one end as the other way at the other. */
export function leanOf(edge: RigLedge, at: number): number {
  const { box, alongZ } = edge;
  const middle = (alongZ ? box.z0 + box.z1 : box.x0 + box.x1) / 2;
  return (at - middle) * Math.tan(slantOn(edge)) * (alongZ ? -1 : 1);
}
/** Whether there is room for no more than fingertips on what a hand holds. */
export const isCrimp = ({ L }: RigHold): boolean => !!(L.box as Kept).crimp;
/** Whether the box a hand holds has been taken out of the world. */
export const isGone = ({ L }: RigHold): boolean => !!(L.box as Kept).isGone;
/** Where boxes came or went, and which state of the world that made. */
type Change = { state: number; x0: number; z0: number; x1: number; z1: number };

/** A square of the map, `PIERCE` metres wide, through one cube of rock: from y0 to y1 boxes say what is solid, not the hill. */
type Pierced = RigBox & { square: string };
const PIERCE = 0.5;
const squareAt = (x: number, z: number) => `${Math.floor(x / PIERCE + 0.25)},${Math.floor(z / PIERCE + 0.25)}`;

/** The top of what is left of the hill at y, or failing that under it, where boxes tell of some of it: `told`, highest first. */
function topOfHill(told: readonly Pierced[], hill: number, y: number): number {
  let top = hill;
  for (const { y0, y1 } of told) {
    if (y1 < top && Math.min(y, hill) >= y1) return top;
    top = Math.min(top, y0);
  }
  return top;
}

/** Rock as it is drawn, which only the page knows. */
export type Skin = {
  /** Moves a spot until none of it is within `r`, or for so many rounds. Gives whether it came clear. */
  clear(spot: Point, r: number): boolean;
  /** How much of a way is open, from 0 to 1. */
  along(x: number, y: number, z: number, dx: number, dy: number, dz: number): number;
};
const BARE: Skin = { clear: () => true, along: () => 1 };
/** A hold is looked for just off the rock it is on, and a little may still be in the way, in metres: fingers go over an edge, and holds are not quite where they are drawn. */
const OFF_ROCK = 0.03;
const HIDES = 0.08;

type FaceBox = RigBox & { face: RunFace };
/** While they run along a face, rock that stands out of it by less than this is no bar. */
const SKIMMED = 0.36;
/** How far about them such rock is looked for: as far off as a run begins. */
const SKIMS = 1.5;

/** What a ray or a body meets when it meets the hills themselves. */
const HILL = { solid: true, thin: false, noLedge: true, kind: "hill" } as RigBox;
/** The body of a rock face stands for its shape only roughly; whoever made its holds has felt for room on them. */
const ROCK = "rock";
/** How far in front of what is drawn that may stand, and the box of a turned block of masonry. */
const ROUGHLY = 0.3;
/** A ledge this near the ground has no room for a hand under it. */
const BURIED = 0.12;
/** Anything asked about smaller than this is a fingertip, and fingers feel what a body passes through. */
const FINGERTIP = 0.003;
const RAY_STEP = 0.6;
const MOST_RAY_STEPS = 30;
/** Boxes further from a change than this keep the ledges they had. */
const BESIDE = 0.2;
const MOST_CHANGES = 64;
/** A roof no further than this from an edge is what is behind it. */
const ROOF = 0.2;

/** Smooth hills with boxes standing on them: rock where the hills are too steep to walk, and whatever people built.
 * Ledges are worked out only for boxes a hand comes near. */
export class Ground extends PA.World {
  private state = 1;
  /** The latest changes, oldest first. Ledges older than the first of these are worked out again regardless. */
  private readonly changes: Change[] = [];

  readonly faces = new Faces();
  skin = BARE;

  /** Whether drawn rock, or a wall that people built, hides a hold from where they look. */
  isHidden(from: Point, hold: RigHold): boolean {
    const way = { x: hold.x + hold.nx * OFF_ROCK - from.x, y: hold.y + OFF_ROCK - from.y, z: hold.z + hold.nz * OFF_ROCK - from.z };
    const isBarred = (open: number) => (1 - open) * Math.hypot(way.x, way.y, way.z) > HIDES;
    return isBarred(this.masonryAlong(from, way)) || isBarred(this.skin.along(from.x, from.y, from.z, way.x, way.y, way.z));
  }

  /** How much of a way is open, from 0 to 1, before a block of masonry that is drawn just as its box is. Turned ones are not asked about, nor the boxes of edges. */
  private masonryAlong({ x, y, z }: Point, way: Point): number {
    const met = super.query(
      Math.min(x, x + way.x), Math.min(y, y + way.y), Math.min(z, z + way.z),
      Math.max(x, x + way.x), Math.max(y, y + way.y), Math.max(z, z + way.z), this.between,
    ) as Kept[];
    const exact = met.filter((box) => !isRough(box) && !box.sides);
    return Math.min(1, ...exact.map((box) => entryInto(box, { x, y, z }, way)));
  }
  private readonly between: RigBox[] = [];

  /** Of each square, where boxes tell of it. */
  private readonly pierced = new Map<string, Pierced[]>();

  constructor(private readonly hills: Floor) {
    super();
    this.killY = -900;
  }

  readonly floor: Floor = (x, z, y) => {
    const hill = this.hills(x, z, y);
    const told = this.pierced.size ? this.pierced.get(squareAt(x, z)) : undefined;
    return told ? topOfHill(told, hill, y) : hill;
  };

  /** How high the open hillside is, for a body at y; nothing where boxes say what is there, or if it is overhead. */
  hillside(x: number, z: number, y: number): number | null {
    const hill = this.hills(x, z, y);
    return this.floor(x, z, y) === hill ? hill : null;
  }

  private pierce(box: Pierced) {
    const told = this.pierced.get(box.square) ?? [];
    this.pierced.set(box.square, [...told, box].sort((a, b) => b.y1 - a.y1));
  }

  private mend(box: Pierced) {
    const told = this.pierced.get(box.square)!.filter((other) => other !== box);
    if (told.length) this.pierced.set(box.square, told);
    else this.pierced.delete(box.square);
  }

  /** Adds boxes given as [x0, y0, z0, x1, y1, z1, how solid] (0 what stands for a turned block, which is only roughly there: its holds are told apart; or 8, the same for part of one that slopes, as the slats of a roof do; 1 all through, 2 to hands and feet, 3 with no holds,
   * 4 the body of rock: no holds either, and never in the way of a hand's room on what is set into it;
   * 5 a top with room for fingertips only; or 6, which is no box but a face to run along, from (x0, z0) to (x1, z1), open to the right; or 7, a square where from y0 to y1 the ground is not the hill's but only what other boxes say;
   * plus 8 for each side that has a top edge to hold, 8 +x, 16 -x, 32 +z, 64 -z, or nothing if any may; and
   * over that, times 128, how far the stone's face is turned from that side, as `slantOf` reads it). */
  addBoxes(all: Float64Array): RigBox[] {
    const boxes: RigBox[] = [];
    for (let i = 0; i < all.length; i += 7) {
      const how = all[i + 6] % 8;
      if (how === HOW.FACE) {
        const [x0, y0, z0, x1, y1, z1] = all.subarray(i, i + 6);
        boxes.push({ ...HILL, x0, y0, z0, x1, y1, z1, kind: ROCK, face: this.faces.add(x0, y0, z0, x1, y1, z1) } as FaceBox);
        continue;
      }
      if (how === HOW.PIERCED) {
        const [x0, y0, z0, x1, y1, z1] = all.subarray(i, i + 6);
        const square = { ...HILL, x0, y0, z0, x1, y1, z1, kind: ROCK, square: squareAt((x0 + x1) / 2, (z0 + z1) / 2) } as Pierced;
        this.pierce(square);
        boxes.push(square);
        continue;
      }
      const box = {
        x0: all[i], y0: all[i + 1], z0: all[i + 2], x1: all[i + 3], y1: all[i + 4], z1: all[i + 5],
        solid: true, thin: how === HOW.HANDS_AND_FEET || how === HOW.CRIMP, crimp: how === HOW.CRIMP, noLedge: how === HOW.SMOOTH || how === HOW.ROCK || how === HOW.ROUGH, rough: how === HOW.ROUGH, isSlat: all[i + 6] === HOW.SLAT, kind: how === HOW.ROCK ? ROCK : "wall", st: 0,
        sides: how === HOW.ROUGH ? undefined : Math.floor(all[i + 6] / 8) % 16 || undefined, slant: slantOf(all[i + 6]),
      } as Kept;
      (this as unknown as Hash)._insert(box);
      boxes.push(box);
    }
    this.changed(boxes);
    return boxes;
  }

  /** What a body only grazes does not stop it, and what it is a hair inside still does: put down against a wall, it can
   * walk along it and not into it. */
  override clip(...[x0, y0, z0, x1, y1, z1, axis, by, hit]: Parameters<InstanceType<typeof PA.World>["clip"]>): number {
    const slimmer = (far: number) => super.clip(x0 + SLACK, y0, z0 + SLACK, x1 - SLACK, y1, z1 - SLACK, axis, far, hit);
    if (axis === 1 || by === 0) return slimmer(by);
    const slack = Math.sign(by) * SLACK;
    const far = slimmer(by + slack);
    if (far === by + slack) return by;
    return by > 0 ? Math.max(0, far - slack) : Math.min(0, far - slack);
  }

  /** Does something as if the rock about a spot stood out no further than a face they run along; or, with no face, as if there were none. */
  skimming<R>({ x, y, z }: Point, face: RunFace | null, then: () => R): R {
    const isOut = (box: RigBox) =>
      !face || ((face.nx > 0 ? box.x1 : box.x0) - face.x) * face.nx + ((face.nz > 0 ? box.z1 : box.z0) - face.z) * face.nz < SKIMMED;
    const passed = keep(super.query(x - SKIMS, y - SKIMS, z - SKIMS, x + SKIMS, y + 5, z + SKIMS, []), (box) => box.kind === ROCK && !box.thin && isOut(box));
    for (const box of passed) box.thin = true;
    try {
      return then();
    } finally {
      for (const box of passed) box.thin = false;
    }
  }

  /** The highest there is to stand on at a spot, rock or hill, that is no higher than `most`. */
  topAt(x: number, z: number, from: number, most: number): number {
    let top = this.floor(x, z, most);
    if (top > most) return Infinity;
    for (const box of this.query(x, from, z, x, most, z, this.under)) if (!box.thin && box.y1 <= most && box.y1 > top) top = box.y1;
    return top;
  }
  private readonly under: RigBox[] = [];

  /** Whether there is a roof by a spot, or anything else that people built of thin slabs that slope. What is only turned about the upright is none. */
  isRoofAt(x: number, y: number, z: number): boolean {
    return super.query(x - ROOF, y - ROOF, z - ROOF, x + ROOF, y + ROOF, z + ROOF, this.under).some((box) => (box as Kept).isSlat);
  }

  take(boxes: RigBox[]) {
    const hash = this as unknown as Hash;
    const cells = hash.grid as Map<number, RigBox[]>;
    // The rig leaves an emptied cell in its map, and someone who walks for an hour empties a great many.
    for (const box of boxes) {
      if ("square" in box) {
        this.mend(box as Pierced);
        continue;
      }
      if ("face" in box) {
        this.faces.take((box as FaceBox).face);
        continue;
      }
      hash.grid = {
        get(key) {
          const cell = cells.get(key);
          if (cell?.length === 1 && cell[0] === box) cells.delete(key);
          return cell;
        },
      };
      hash._unindex(box);
      (box as Kept).isGone = true;
    }
    hash.grid = cells;
    this.changed(boxes);
  }

  private changed(boxes: RigBox[]) {
    // Rock comes and goes a few hundred boxes at a time. Its edges were felt out when it was made, and it stands clear of what people build, so nobody's ledges change.
    if (boxes.every((box) => box.kind === ROCK || (box as Kept).sides)) return;
    const change = { state: ++this.state, x0: Infinity, z0: Infinity, x1: -Infinity, z1: -Infinity };
    for (const box of boxes) {
      change.x0 = Math.min(change.x0, box.x0);
      change.z0 = Math.min(change.z0, box.z0);
      change.x1 = Math.max(change.x1, box.x1);
      change.z1 = Math.max(change.z1, box.z1);
    }
    this.changes.push(change);
    if (this.changes.length > MOST_CHANGES) this.changes.shift();
  }

  /** Whether nothing beside a box has come or gone since its ledges were worked out. */
  private isFresh({ x0, z0, x1, z1, ledgesAt }: Kept): boolean {
    if (ledgesAt === undefined || ledgesAt < this.changes[0].state - 1) return false;
    return !this.changes.some(
      (c) => c.state > ledgesAt && c.x0 < x1 + BESIDE && c.x1 > x0 - BESIDE && c.z0 < z1 + BESIDE && c.z1 > z0 - BESIDE,
    );
  }

  private isFeeling = false;
  /** Whether room for a hand was felt for as the box was made: then other edges felt for beside it are no bar to it either. */
  private isFelt = false;
  override _ledgesOf(box: RigBox): RigLedge[] {
    this.isFeeling = true;
    this.isFelt = (box as Kept).sides !== undefined;
    const ledges = super._ledgesOf(box);
    this.isFeeling = false;
    return ledges;
  }

  override query(...room: Parameters<InstanceType<typeof PA.World>["query"]>): RigBox[] {
    const met = super.query(...room);
    return this.isFeeling ? keep(met, (box) => box.kind !== ROCK && !(this.isFelt && (!!(box as Kept).sides || (box as Kept).rough))) : met;
  }

  override blocked(x0: number, y0: number, z0: number, x1: number, y1: number, z1: number): RigBox | null {
    if (x1 - x0 < FINGERTIP) return this.query(x0, y0, z0, x1, y1, z1)[0] ?? null;
    const met = super.blocked(x0, y0, z0, x1, y1, z1);
    return met ?? (this.floor((x0 + x1) / 2, (z0 + z1) / 2, y1) > y0 + 0.02 ? HILL : null);
  }

  override raycast(...ray: Parameters<InstanceType<typeof PA.World>["raycast"]>): number {
    return this.cast(0, ...ray);
  }

  /** How far along this way rock is seen, no further than `most`; for ever if none is. What is only roughly there may stand out in front of holds that are in plain sight. */
  seenAsFarAs({ x, y, z }: Point, way: Point, most: number): number {
    const met = this.cast(ROUGHLY, x, y, z, way.x * most, way.y * most, way.z * most);
    return met <= 1 ? met * most : Infinity;
  }

  /** As `raycast`, by so much into what is only roughly there. */
  private cast(into: number, ...[x, y, z, dx, dy, dz, info]: Parameters<InstanceType<typeof PA.World>["raycast"]>): number {
    const hit: NonNullable<typeof info> = info ?? {};
    let met = super.raycast(x, y, z, dx, dy, dz, hit);
    if (into && met <= 1 && hit.box && isRough(hit.box as Kept)) met = Math.min(1, met + into / Math.hypot(dx, dy, dz));
    const steps = Math.min(MOST_RAY_STEPS, Math.ceil(Math.hypot(dx, dy, dz) / RAY_STEP));
    const last = Math.min(1, met);
    const isInHill = (t: number) => y + dy * t < this.floor(x + dx * t, z + dz * t, y + dy * t);
    if (isInHill(0)) return met;
    for (let i = 1; i <= steps; i++) {
      if (!isInHill((last * i) / steps)) continue;
      if (info) info.box = HILL;
      return whereFirst(isInHill, (last * (i - 1)) / steps, (last * i) / steps);
    }
    return met;
  }

  override ledgesNear(x: number, z: number, r: number, out: RigLedge[], y0: number, y1: number): RigLedge[] {
    out.length = 0;
    for (const box of this.query(x - r, y0 - 0.01, z - r, x + r, y1 + 0.01, z + r, this.near) as Kept[]) {
      if (box.noLedge || box.y1 < y0 || box.y1 > y1) continue;
      if (box.ledgesAt !== this.state) {
        if (!this.isFresh(box)) box.ledges = this._ledgesOf(box).filter((l) => this.isClear(l));
        box.ledgesAt = this.state;
      }
      out.push(...box.ledges!);
    }
    return out;
  }
  private readonly near: RigBox[] = [];

  private isClear({ alongZ, e, lo, hi, y, nx, nz }: RigLedge): boolean {
    const mid = (lo + hi) / 2;
    const [x, z] = alongZ ? [e, mid] : [mid, e];
    return this.floor(x + nx * 0.15, z + nz * 0.15, y) < y - BURIED;
  }
}

/** Between where something is not so and where it is, how far along it comes to be: to a few millimetres, for a step of a ray. */
function whereFirst(isSo: (t: number) => boolean, not: number, so: number): number {
  for (let halving = 0; halving < 8; halving++) {
    const mid = (not + so) / 2;
    if (isSo(mid)) so = mid;
    else not = mid;
  }
  return so;
}

/** How far along a way, as a share of it, it enters a box from outside; for ever if it does not. */
function entryInto({ x0, y0, z0, x1, y1, z1 }: RigBox, from: Point, way: Point): number {
  const sides = [[x0, x1, from.x, way.x], [y0, y1, from.y, way.y], [z0, z1, from.z, way.z]];
  const spans = sides.map(([low, high, at, by]) => [(low - at) / by, (high - at) / by].sort((a, b) => a - b));
  const [enters, leaves] = [Math.max(...spans.map(([first]) => first)), Math.min(...spans.map(([, last]) => last))];
  return enters >= 0 && enters < leaves ? enters : Infinity;
}

const isRough = ({ kind, rough = false }: Kept): boolean => kind === ROCK || rough;

/** Leaves only those that will do, in the same list. */
function keep(boxes: RigBox[], isKept: (box: RigBox) => boolean): RigBox[] {
  let kept = 0;
  for (const box of boxes) if (isKept(box)) boxes[kept++] = box;
  boxes.length = kept;
  return boxes;
}
