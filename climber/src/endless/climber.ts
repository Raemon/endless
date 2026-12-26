import { BlockClimber } from "../climber/blockClimber";
import { isOnFoot, PA, type RigHold, type RigInput } from "../climber/pa";
import { isGone, type Ground } from "./ground";

const T = PA.TUNE;

/** Climbs here are longer than the climbing game's, and nobody has chalked the holds: hands last about half as long again. */
const LASTING = 0.65;
const tuned = T as unknown as { strain: number[] };
tuned.strain = tuned.strain.map((each) => each * LASTING);

/** Stairs and shelves of rock are taken at a run too, and the eye goes up them as one slope. */
T.camStepW = 7;

/** Slopes, as rise over run. Past `HARD` every step up costs; past `LOOSE` the ground goes from under the feet. */
const HARD = 0.25;
const LOOSE = 0.86;
const SLIDE_PULL = 11;
const SLIDE_DRAG = 1.5;
/** Running down anything steeper than this, faster than this, for this long, ends in a tumble. */
const HEADLONG_SLOPE = 0.5;
const HEADLONG_SPEED = 5;
const HEADLONG_SECONDS = 1.1;
/** Deeper than this a body on the bottom floats off it. */
const AFLOAT = 1.35;

/** How fast the eye takes up a change of slope. The hills are flat pieces two metres across, and it rides over their joins;
 * the further that leaves it from its place, the faster it comes back. */
const EASE = 2.5;
const EASE_PER_METRE = 15;

type Move = { hx: boolean; hz: boolean; hy: number };
type Inner = {
  moveCollide(dx: number, dy: number, dz: number, allowStep: boolean, res: Move): void;
  probeDown(most: number): number;
  enterSwim(): void;
};

/** The climber on open hills: feet follow the ground's own slope, and steep ground is hard to climb and harder to come
 * down. What they climb by hand is the boxes, as anywhere. */
export class HillClimber extends BlockClimber {
  /** How fast loose ground is carrying them, and which way. */
  readonly scree = { x: 0, z: 0 };
  private headlong = 0;
  /** How far the eye is from where the hill would put it, and how fast the hill was lifting them at the last tick. */
  private readonly ease = { x: 0, v: 0 };
  private rising = 0;
  private lifted = 0;
  private readonly moved: Move = { hx: false, hz: false, hy: 0 };

  constructor(readonly hills: Ground) {
    super(hills);
  }

  /** The hills' slope where they stand, uphill along (x, z); nothing if they are up on something. */
  slope(): { x: number; z: number } {
    const { x, y, z } = this.pos;
    const { floor } = this.hills;
    if (y > floor(x, z, y) + 0.06) return { x: 0, z: 0 };
    const e = 0.45;
    return { x: (floor(x + e, z, y) - floor(x - e, z, y)) / (2 * e), z: (floor(x, z + e, y) - floor(x, z - e, y)) / (2 * e) };
  }

  override tick(seconds: number, input: RigInput) {
    const { ease } = this;
    const wasOnFoot = isOnFoot(this);
    this.lifted = 0;
    super.tick(seconds, input);
    const rising = isOnFoot(this) ? this.lifted / seconds : 0;
    if (wasOnFoot && isOnFoot(this)) ease.v -= rising - this.rising;
    this.rising = rising;
    PA.spring(ease, 0, EASE + EASE_PER_METRE * Math.abs(ease.x), 1, seconds);
    this.camStep += ease.x;
  }

  override reset(at: Parameters<BlockClimber["reset"]>[0]) {
    super.reset(at);
    if (this.ease) this.ease.x = this.ease.v = this.rising = 0;
  }

  override tickLoco(seconds: number, input: RigInput) {
    const { walkSpeed, runSpeed } = T;
    const slope = this.onGround ? this.slope() : { x: 0, z: 0 };
    const steep = Math.hypot(slope.x, slope.z);
    const speed = Math.hypot(this.vel.x, this.vel.z);
    const climb = speed > 0.1 ? (this.vel.x * slope.x + this.vel.z * slope.z) / speed : 0;
    const share = climb > HARD ? Math.max(0.3, 1 - (climb - HARD) * 0.9) : climb < -LOOSE ? 0.75 : 1;
    Object.assign(T, { walkSpeed: walkSpeed * share, runSpeed: runSpeed * share });
    super.tickLoco(seconds, input);
    Object.assign(T, { walkSpeed, runSpeed });
    if (!isOnFoot(this)) return;
    this.slip(seconds, slope, steep);
    this.headlong = climb < -HEADLONG_SLOPE && speed > HEADLONG_SPEED ? this.headlong + seconds : 0;
    if (this.headlong > HEADLONG_SECONDS) {
      this.headlong = 0;
      this.die("tumble");
    }
    const { water } = this.world;
    if (water && this.pos.y < water.y - AFLOAT) (this as unknown as Inner).enterSwim();
  }

  private slip(seconds: number, slope: { x: number; z: number }, steep: number) {
    const { scree } = this;
    const pull = Math.max(0, steep - LOOSE) * SLIDE_PULL * (this.crouched ? 0.45 : 1);
    if (steep > 0) {
      scree.x -= (slope.x / steep) * pull * seconds;
      scree.z -= (slope.z / steep) * pull * seconds;
    }
    const kept = Math.exp(-(pull > 0 ? SLIDE_DRAG : 7) * seconds);
    scree.x *= kept;
    scree.z *= kept;
    if (Math.hypot(scree.x, scree.z) < 0.02) return;
    this.pushed(scree.x * seconds, scree.z * seconds);
  }

  pushed(x: number, z: number) {
    this.moveCollide(x, 0, z, true, this.moved);
  }

  /** The rig's own boxes first, then the hill. */
  moveCollide(dx: number, dy: number, dz: number, allowStep: boolean, res: Move) {
    const rig = PA.Player.prototype as unknown as Inner;
    rig.moveCollide.call(this, dx, dy, dz, allowStep, res);
    const { pos } = this;
    const ground = this.hills.floor(pos.x, pos.z, pos.y);
    if (pos.y >= ground) return;
    this.lifted += ground - pos.y;
    pos.y = ground;
    if (dy <= 0) res.hy = -1;
  }

  /** Feet stay on a slope as it falls away; the rig smooths over steps, and a hillside is not one. */
  probeDown(most: number): number {
    const rig = PA.Player.prototype as unknown as Inner;
    const drop = rig.probeDown.call(this, most);
    const { pos } = this;
    const down = pos.y - this.hills.floor(pos.x, pos.z, pos.y);
    if (down > most || (drop >= 0 && drop < down)) return drop;
    if (down > 0) {
      pos.y -= down;
      this.lifted -= down;
    }
    return 0;
  }

  /** Funwalking's climber always gets up. Here a long fall is the end, on rock or on water; a tumble is only a tumble. */
  override die(cause: string, impact = 0) {
    if (cause === "fall") PA.Player.prototype.die.call(this, cause, impact);
    else super.die(cause, impact);
  }
}

/** Funwalking feels for what a hand holds with what stops a body, and lets go if nothing does. Here a hand may hold what a
 * body passes through, a stone standing out of a wall or a knob of rock, so it is asked for by name. */
(HillClimber.prototype as unknown as { isStillThere(hold: RigHold): boolean }).isStillThere = (hold) => !isGone(hold);
