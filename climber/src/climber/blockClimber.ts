import type { BlockWorld } from "./blockWorld";
import { METRES_PER_BLOCK } from "./metres";
import { lerp } from "@/lib/math";
import { nearestWhere } from "@/lib/nearestPlace";
import { PA, type Point, type RigInput } from "./pa";

const T = PA.TUNE;

T.coldTime = Infinity; // Water here never chills.

/** Low enough for a gap one block high, crept along flat; the eye just under the top of it. */
const CREEP_HEIGHT = METRES_PER_BLOCK - 0.02;
const CREEP_EYE = CREEP_HEIGHT - 0.12;
/** How far ahead a gap too low to crouch in is noticed, in metres. */
const CREEP_AHEAD = 0.3;
/** How far inside a wall and its top a hold is felt for, to know the block held is still there. */
const FELT = 0.02;
/** A fall that would kill on the mountain costs this many seconds of stumbling here, and nothing else. */
const WORST_LANDING_SECONDS = 1.1;

/** How long after a click an empty hand still takes what comes in reach, in seconds. On a wall the rig says how long. */
const ASKS_ON_FOOT = 0.35;
const ASKS_IN_AIR = 1.2;

/** A body found inside a block looks for room this far at a time, up to so far, in metres, and goes there this fast. */
const NUDGE = 0.03;
const MOST_NUDGE = 0.6;
const NUDGED_A_SECOND = 2;
/** No rock is higher than this over anyone in it, in metres. */
const HIGHEST_ROCK = 60;
/** How far inside a wall a body may be for the rig's `fits` still to say there is room. So far in, the wall must stop it; any
 * further, and it is moved out. */
export const SLACK = 0.005;
/** Half the width of what of somebody hanging must be in rock for them to be caught in it. */
const CORE = 0.1;
/** Ways to be in a low place. */
const LOW = [
  { height: T.crouchH, eye: T.eyeCrouch },
  { height: CREEP_HEIGHT, eye: CREEP_EYE },
];
const NUDGED_WAYS = [
  [1, 0, 0],
  [-1, 0, 0],
  [0, 0, 1],
  [0, 0, -1],
  [0, 1, 0],
  [0, -1, 0],
  [0.71, 0, 0.71],
  [0.71, 0, -0.71],
  [-0.71, 0, 0.71],
  [-0.71, 0, -0.71],
];

/** The rig's climber in a world of blocks: gaps a block high can be crept through, blocks can go from under a hand, and
 * no fall is the end. */
export class BlockClimber extends PA.Player {
  /** Whether they have fallen out of the bottom of the world. */
  isLost = false;

  constructor(world: BlockWorld) {
    super(world);
    this.gripMode = "toggle";
  }

  override reset(at: Point & { yaw: number }) {
    super.reset(at);
    this.isLost = false;
  }

  override tickLoco(seconds: number, input: RigInput) {
    super.tickLoco(seconds, input);
    if (this.mode === "loco" && this.crouched) this.getDown();
  }

  /** A click with an empty hand always asks for a hold. To the rig a second click, after one that found nothing, takes
   * the first back, and a click that found nothing on foot is remembered until some later jump. */
  override updateArming(input: RigInput) {
    const { hands, time } = this;
    hands.forEach((hand, index) => {
      if (hand.state !== "free" || !hand.armed) return;
      if (input.grabPressed[index] || time - hand.pressT > (this.onGround ? ASKS_ON_FOOT : ASKS_IN_AIR)) hand.armed = false;
    });
    super.updateArming(input);
  }

  /** No fall is the end: what would have been is a worse landing. */
  override die(cause: string, impact = 0) {
    if (cause === "abyss") this.isLost = true;
    else if (this.mode === "swim") this.plungeIn(impact);
    else this.stumble();
  }

  get isCreeping(): boolean {
    return this.crouched && this.height === CREEP_HEIGHT;
  }

  /** Whether they are on their way out of a block. */
  protected isMakingRoom = false;

  /** Lets go with any hand whose hold has been dug away or has fallen, and moves out of blocks that have come into the
   * body, to the nearest place there is room. */
  followWorld(seconds: number) {
    for (const hand of this.hands) if (hand.hold && !this.isStillThere(hand.hold)) this.releaseHand(hand);
    if (this.mode === "swim" && !this.world.water) this.mode = "loco";
    this.isMakingRoom = this.canMakeRoom() && (this.isCaught() || (this.isMakingRoom && !this.fitsHere()));
    if (this.isMakingRoom) this.makeRoom(seconds);
  }

  private canMakeRoom(): boolean {
    return this.mode === "loco" || this.mode === "swim" || this.mode === "hang";
  }

  /** Whoever hangs is hard up against the rock, and only caught if it is through the middle of them. */
  private isCaught(): boolean {
    return this.mode === "hang" ? this.isBuried(CORE) : this.isBuried();
  }

  private fitsHere(): boolean {
    const { x, y, z } = this.pos;
    return this.fits(x, y, z, this.height);
  }

  private isStillThere({ x, y, z, nx, nz }: Point & { nx: number; nz: number }): boolean {
    const [inX, inZ] = [x - nx * FELT, z - nz * FELT];
    const r = FELT / 4;
    return this.world.blocked(inX - r, y - FELT - r, inZ - r, inX + r, y - FELT + r, inZ + r) !== null;
  }

  /** The rig leaves off here when a fall into water would kill, so this is the rest of getting wet. */
  private plungeIn(impact: number) {
    Object.assign(this.vel, { x: this.vel.x * 0.4, y: -4, z: this.vel.z * 0.4 });
    this.stun = 0.6;
    this.emit("splash", { v: impact });
  }

  private stumble() {
    this.vel.x *= 0.15;
    this.vel.z *= 0.15;
    this.momentum = 0;
    this.stun = WORST_LANDING_SECONDS;
    this.emit("land", { v: T.deathV, hard: true });
  }

  private isBuried(r = T.halfW - SLACK - 0.001): boolean {
    const { x, y, z } = this.pos; // and blocks no higher than a foot are stood on
    return this.world.blocked(x - r, y + 0.1, z - r, x + r, y + this.height - 0.1, z + r) !== null;
  }

  private makeRoom(seconds: number) {
    const isHanging = this.mode === "hang";
    if (!isHanging && this.duck()) return;
    const near = this.roomNearby();
    if (near) this.easeTowards(near, NUDGED_A_SECOND * seconds);
    else if (isHanging) this.hands.forEach((hand) => hand.hold && this.releaseHand(hand));
    else this.moveToRoom();
  }

  /** Whoever is put down standing where there is only room to crouch or creep does that. */
  private duck(): boolean {
    const { x, y, z } = this.pos;
    const low = LOW.find(({ height }) => height < this.height && this.fits(x, y, z, height));
    if (!low) return false;
    Object.assign(this, { crouched: true, height: low.height, eyeOff: low.eye, eyeOffT: low.eye, eyeV: 0 });
    return true;
  }

  private moveToRoom() {
    const { x, y, z } = this.pos;
    const cell = [x, z, y].map((metres) => Math.floor(metres / METRES_PER_BLOCK)) as [number, number, number];
    const found = nearestWhere(cell, (...at) => this.hasRoomToStand(middleOf(at)));
    const to = found ? middleOf(found) : this.roomAbove();
    if (!to) return;
    const { stamina, exhausted } = this;
    this.reset({ ...to, yaw: this.yaw });
    Object.assign(this, { stamina, exhausted });
  }

  /** The rig can itself leave a body a little way inside a block, as when a hand lets go under a roof. */
  private roomNearby(): Point | null {
    const { x, y, z } = this.pos;
    for (let by = NUDGE; by <= MOST_NUDGE; by += NUDGE) {
      for (const [dx, dy, dz] of NUDGED_WAYS) {
        const at = { x: x + dx * by, y: y + dy * by, z: z + dz * by };
        if (this.fits(at.x, at.y, at.z, this.height)) return at;
      }
    }
    return null;
  }

  private easeTowards({ x, y, z }: Point, most: number) {
    const { pos, vel } = this;
    const share = Math.min(1, most / Math.hypot(x - pos.x, y - pos.y, z - pos.z));
    if (y > pos.y) vel.y = Math.max(vel.y, 0);
    if (share < 1) vel.x = vel.z = 0; // or they would walk further in than this takes them out
    Object.assign(pos, { x: lerp(pos.x, x, share), y: lerp(pos.y, y, share), z: lerp(pos.z, z, share) });
  }

  /** For whoever is deep in rock that came after they did. */
  private roomAbove(): Point | null {
    const { x, y, z } = this.pos;
    for (let up = NUDGE; up < HIGHEST_ROCK; up += NUDGE) if (this.fits(x, y + up, z, T.standH)) return { x, y: y + up, z };
    return null;
  }

  private hasRoomToStand({ x, y, z }: Point): boolean {
    return this.fits(x, y, z, T.standH) && !this.fits(x, y - 0.3, z, 0.2);
  }

  private getDown() {
    const { x, y, z } = this.pos;
    const speed = Math.hypot(this.vel.x, this.vel.z);
    const fitsAhead = (height: number) => {
      if (speed < 0.05) return true;
      const [dx, dz] = [(this.vel.x / speed) * CREEP_AHEAD, (this.vel.z / speed) * CREEP_AHEAD];
      return this.fits(x + dx, y, z + dz, height);
    };
    const canCrouch = this.fits(x, y, z, T.crouchH);
    const mustCreep = !canCrouch || (!fitsAhead(T.crouchH) && fitsAhead(CREEP_HEIGHT));
    this.height = mustCreep ? CREEP_HEIGHT : T.crouchH;
    this.eyeOffT = mustCreep ? CREEP_EYE : T.eyeCrouch;
  }
}

/** The middle of a cell's floor, in metres. */
function middleOf([x, y, z]: [number, number, number]): Point {
  return { x: (x + 0.5) * METRES_PER_BLOCK, y: z * METRES_PER_BLOCK + 1e-4, z: (y + 0.5) * METRES_PER_BLOCK };
}
