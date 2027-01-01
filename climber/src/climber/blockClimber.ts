import type { BlockWorld } from "./blockWorld";
import { METRES_PER_BLOCK } from "./metres";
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
  private isMakingRoom = false;

  /** Lets go with any hand whose hold has been dug away or has fallen, and moves out of blocks that have come into the
   * body, to the nearest place there is room. */
  followWorld(seconds: number) {
    for (const hand of this.hands) if (hand.hold && !this.isStillThere(hand.hold)) this.releaseHand(hand);
    if (this.mode === "swim" && !this.world.water) this.mode = "loco";
    const canMove = this.mode === "loco" || this.mode === "swim";
    this.isMakingRoom = canMove && (this.isMakingRoom || this.isBuried());
    if (this.isMakingRoom) this.makeRoom(seconds);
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

  private isBuried(): boolean {
    const { x, y, z } = this.pos;
    // Blocks no higher than a foot are stood on; and `fits` lets them be a hair inside what is beside them.
    const r = T.halfW - 0.01;
    return this.world.blocked(x - r, y + 0.1, z - r, x + r, y + this.height - 0.1, z + r) !== null;
  }

  private makeRoom(seconds: number) {
    if (this.nudgeFree(NUDGED_A_SECOND * seconds)) return;
    const { x, y, z } = this.pos;
    const cell = [x, z, y].map((metres) => Math.floor(metres / METRES_PER_BLOCK)) as [number, number, number];
    const found = nearestWhere(cell, (...at) => this.hasRoomToStand(middleOf(at)));
    if (!found) return;
    const { stamina, exhausted } = this;
    this.reset({ ...middleOf(found), yaw: this.yaw });
    Object.assign(this, { stamina, exhausted });
  }

  /** The rig can itself leave a body a little way inside a block, as when a hand lets go under a roof. Goes up to `most`
   * towards where there is room; nowhere, if none is near. */
  private nudgeFree(most: number): boolean {
    const { x, y, z } = this.pos;
    for (let by = 0; by <= MOST_NUDGE; by += NUDGE) {
      for (const [dx, dy, dz] of NUDGED_WAYS) {
        if (!this.fits(x + dx * by, y + dy * by, z + dz * by, this.height)) continue;
        const now = Math.min(by, most);
        Object.assign(this.pos, { x: x + dx * now, y: y + dy * now, z: z + dz * now });
        this.vel.y = Math.max(this.vel.y, 0);
        this.isMakingRoom = now < by;
        return true;
      }
    }
    return false;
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
