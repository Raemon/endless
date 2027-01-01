import { lerp } from "@/lib/math";
import { BlockClimber } from "../climber/blockClimber";
import { isOnFoot, PA, type Point, type RigHand, type RigHold, type RigInput, type StandSpot } from "../climber/pa";
import { isCrimp, isGone, type Ground } from "./ground";
import { HEAD } from "./head";
import { canLeanTo, leanTo } from "./lean";
import { stayOnRock, wallAhead } from "./wallrun";

const T = PA.TUNE;

/** Climbs here are longer than the climbing game's, and nobody has chalked the holds: hands last about half as long again. */
const LASTING = 0.65;
const tuned = T as unknown as { strain: number[] };
tuned.strain = tuned.strain.map((each) => each * LASTING);

/** An edge with room for fingertips only is for getting past: what each hand on one takes of all they have, in a second. */
const CRIMP_COST = 0.1;

/** A leap is for want of any other way up. However hard it is, it takes this much of what the hands have, and there is
 * not another until the feet have been on something. */
const LEAP_COST = 0.5;

/** Stairs and shelves of rock are taken at a run too, and the eye goes up them as one slope. */
T.camStepW = 7;

/** The climbing game's holds are rails and rows of pockets. Stones here lie anyhow: the next hold is often a little past
 * the other hand, and seldom right where one looks. */
T.noCross = 0.25;
/** (So a second click is never needed to put one hand past the other, and what is marked is what a click takes.) */
T.crossAim = Infinity;
/** For the very hold looked at, a hand goes further past the other. Any more than this wrings one of them off. */
const CROSSES = 0.45;
const LOOKED_AT = 0.15;
const SNAP = T.snap;
const SNAP_WIDE = { onWall: 4, onFoot: 1.1 }; // on a wall, with the face right up against it, that is whatever is before the eye
/** How many holds are tried for one the body has room to lean to, and how far about one that it has not are passed over with it. */
const LOOKS_AT_HOLDS = 5;
const BESIDE_IT = 0.12;
type HowToFind = [quiet?: boolean, preview?: boolean, nearest?: boolean, ask?: boolean];

/** Pulling for so many seconds and no higher for it, they are as high as they will get. It is longer than a heave takes to gather. */
const STAYS_RISEN = 0.5;
/** Pulling up under a stone that stands out, they lean out round it: so far at most, and how fast out and back in again, in metres a second. */
const STANDOFF = T.standoff;
const MOST_OUTWARD = 0.35;
const GOES_OUT = 0.5;
const COMES_IN = 0.15;
/** Slower than this a body is held, not pulled up. */
const RISING = 0.05;

/** The tops of rocks here lean and are built of steps, and some are the hill itself. Feet will do with this much rise and
 * fall under them, in metres, if most of the ground under them is that level; and as little as so far below the edge. */
const UNEVEN = 0.24;
const MOST_UNDERFOOT = 6;
const BELOW_EDGE = 0.3;
/** The parts of a body's own square of ground that are felt for. */
const FEET = [-1, 0, 1].flatMap((dx) => [-1, 0, 1].map((dz) => [dx * T.halfW * 0.95, dz * T.halfW * 0.95]));
/** Where behind an edge to look for such a place: how far in, and how far to either side. */
const SPOTS_IN = [0.32, 0.45, 0.6, 0.78];
const SPOTS_ALONG = [0, 0.15, -0.15, 0.32, -0.32];
/** How high over an edge what stands in the way is stepped past; and half the width of a body turned sideways. */
const PAST_LEGS = 0.4;
const SLIM = 0.07;
/** So many edges are looked behind in one tick: a jump along a broken face passes a great many. */
const LOOKS_A_TICK = 4;

/** Slopes, as rise over run. Past `HARD` every step up costs; past `LOOSE` the ground goes from under the feet. */
const HARD = 0.25;
const LOOSE = 0.86;
/** Steeper than this a hill stops them, as a wall does. */
const SHEER = 2.4;
const SLIDE_PULL = 11;
const SLIDE_DRAG = 1.5;
/** Running down anything steeper than this, faster than this, for this long, ends in a tumble. */
const HEADLONG_SLOPE = 0.5;
const HEADLONG_SPEED = 5;
const HEADLONG_SECONDS = 1.1;
/** Off the ground for no longer than this, in seconds, they have only stepped down. */
const STEP_DOWN_SECONDS = 0.15;
/** How long an empty hand gropes for what it cannot have. */
const GROPE_SECONDS = 1;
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
  /** What is looked at, or failing that the nearest to it a hand can get to. */
  override findGrip(hand: RigHand, ...how: HowToFind): RigHold | null {
    this.hills.isAiming = true;
    const found = this.mode === "hang" ? (this.findLookedAt(hand, how) ?? this.findLeaning(hand, how)) : this.findOnFoot(hand, how);
    this.hills.isAiming = false;
    return found;
  }

  private findOnFoot(hand: RigHand, how: HowToFind): RigHold | null {
    const found = super.findGrip(hand, ...how);
    return found || !isOnFoot(this) ? found : this.findWide(hand, how, SNAP_WIDE.onFoot);
  }

  private findWide(hand: RigHand, how: HowToFind, snap: number): RigHold | null {
    T.snap = snap;
    const found = super.findGrip(hand, ...how);
    T.snap = SNAP;
    return found;
  }

  /** The very hold looked at, if it can be had at all. */
  private findLookedAt(hand: RigHand, [quiet, preview, nearest]: HowToFind): RigHold | null {
    if (nearest) return null;
    const { noCross } = T;
    T.noCross = CROSSES;
    const found = this.findWide(hand, [quiet, preview], LOOKED_AT);
    T.noCross = noCross;
    return found && canLeanTo(this, hand, found) ? found : null;
  }

  /** The body is moved to see that there is room for it (`canLeanTo`), and is not turned to face the hold. */
  override roomBelow(...at: Parameters<InstanceType<typeof PA.Player>["roomBelow"]>): boolean {
    return this.mode === "hang" || super.roomBelow(...at);
  }

  /** On a wall, the best of what the body can lean to, rock allowing, without the other hand coming off. */
  private findLeaning(hand: RigHand, how: HowToFind): RigHold | null {
    const { ignore } = this;
    const before = ignore.length;
    let found: RigHold | null = null;
    for (let look = 0; look < LOOKS_AT_HOLDS; look++) {
      found = super.findGrip(hand, ...how) ?? this.findWide(hand, how, SNAP_WIDE.onWall);
      if (!found || canLeanTo(this, hand, found)) break;
      ignore.push({ x: found.x, y: found.y, z: found.z, r: BESIDE_IT, until: this.time });
      found = null;
    }
    ignore.length = before;
    return found;
  }

  override feasibleWith(hand: RigHand, x: number, y: number, z: number, nx: number, nz: number, other: RigHand) {
    return this.mode === "hang" ? leanTo(this, hand, { x, y, z }) !== null : super.feasibleWith(hand, x, y, z, nx, nz, other);
  }

  /** The rig wants a level foot of rock. Failing that, anywhere feet would do. */
  override standSpot(...edge: Parameters<InstanceType<typeof PA.Player>["standSpot"]>): StandSpot | null {
    const level = super.standSpot(...edge);
    if (level) return level;
    if (this.lookedAt !== this.time) Object.assign(this, { lookedAt: this.time, looks: 0 });
    return this.looks++ < LOOKS_A_TICK ? this.unevenSpot(...edge) : null;
  }
  private lookedAt = -1;
  private looks = 0;

  private unevenSpot(...[px, py, pz, nx, nz, up = 0, , back = 0]: Parameters<InstanceType<typeof PA.Player>["standSpot"]>) {
    const ground = this.world as Ground;
    const most = py + Math.max(up, BELOW_EDGE) + UNEVEN;
    let crouched: StandSpot | null = null;
    for (const inward of SPOTS_IN) {
      if (inward < back) continue;
      for (const along of SPOTS_ALONG) {
        const [x, z] = [px - nx * inward - nz * along, pz - nz * inward + nx * along];
        const tops = FEET.map(([dx, dz]) => ground.topAt(x + dx, z + dz, py - BELOW_EDGE - UNEVEN, most));
        const y = Math.max(...tops);
        if (y === Infinity || y < py - BELOW_EDGE || tops.filter((top) => top > y - UNEVEN).length < MOST_UNDERFOOT) continue;
        const spot = { x, y: y + 0.02, z, stand: this.fits(x, y + 0.02, z, T.standH) };
        if ((!spot.stand && (crouched || !this.fits(x, spot.y, z, T.crouchH))) || !this.isWayOver(px + nx * 0.12, pz + nz * 0.12, py, spot)) continue;
        if (spot.stand) return spot;
        crouched = spot;
      }
    }
    return crouched;
  }

  /** Whether the middle of a body gets from in front of an edge to a spot behind it. */
  private isWayOver(fromX: number, fromZ: number, edge: number, { x, y, z }: Point): boolean {
    const low = Math.max(y, edge + 0.02) + 0.02;
    return [0, 0.25, 0.5, 0.75, 1].every((share) => {
      const [atX, atZ] = [lerp(fromX, x, share), lerp(fromZ, z, share)];
      return !this.world.blocked(atX - 0.1, low, atZ - 0.1, atX + 0.1, low + T.crouchH * 0.8, atZ + 0.1);
    });
  }

  /** Stones stand out all round an edge here. A body goes over it if there is room from the hips up, whatever its legs have to step past. */
  override wayOver(eye: Point, x: number, edge: number, z: number, eyeTo: number): boolean {
    if (super.wayOver(eye, x, edge, z, eyeTo)) return true;
    const [low, high] = [edge + PAST_LEGS, Math.max(edge + 0.8, eyeTo + 0.05)];
    if (this.world.blocked(eye.x - SLIM, eye.y, eye.z - SLIM, eye.x + SLIM, high, eye.z + SLIM)) return false;
    return [0.25, 0.5, 0.75, 1].every((share) => {
      const [atX, atZ] = [lerp(eye.x, x, share), lerp(eye.z, z, share)];
      return !this.world.blocked(atX - SLIM, low, atZ - SLIM, atX + SLIM, high, atZ + SLIM);
    });
  }

  /** Looking up the face behind a shelf, the rig climbs on rather than step on to it. Once pulling takes
   * them no higher, there is nothing to climb on by. */
  override lookingAbove(y: number): boolean {
    return this.time - this.risenAt < STAYS_RISEN && super.lookingAbove(y);
  }
  private risenAt = 0;
  private highest = 0;

  /** Pulling up tires them while it takes them up, not while they are as high as their arms go. */
  override updateStamina(seconds: number) {
    const { moveUp } = this;
    if (this.mode !== "hang" || !moveUp || this.eye.y > this.highest + 0.01) Object.assign(this, { risenAt: this.time, highest: this.eye.y });
    this.moveUp = moveUp && this.vel.y > RISING;
    super.updateStamina(seconds);
    this.moveUp = moveUp;
  }

  override gripLoad(): number {
    return super.gripLoad() + this.handsCrimping() * CRIMP_COST;
  }

  private handsCrimping(): number {
    return this.hands.filter(({ state, hold }) => state === "grip" && hold && isCrimp(hold)).length;
  }

  private hasLeapt = false;

  /** Asked for when they cannot, a leap is not so much as gathered for. */
  private holdBackLeap(input: RigInput) {
    if (this.mode !== "hang" || (!this.hasLeapt && this.stamina > LEAP_COST)) return;
    input.jumpPressed = this.charging = false;
    this.jumpBuf = 0;
  }

  override launch() {
    const { stamina } = this;
    super.launch();
    this.stamina = stamina - LEAP_COST;
    this.hasLeapt = true;
  }

  /** Walls that people built are the rig's to find; then the bare faces of cliffs. */
  override tryWallrun(input: RigInput): boolean {
    if (!this.canWallrun(input)) return false;
    const { hills } = this;
    if (hills.skimming(this.pos, null, () => super.tryWallrun(input))) return true;
    const run = wallAhead(this, hills.faces);
    return !!run && this.startWallrun(run);
  }

  override probeWall(dx: number, dz: number, reach: number) {
    return this.mode === "wallrun" && this.wr?.face ? stayOnRock(this, this.hills.faces, reach) : super.probeWall(dx, dz, reach);
  }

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
    this.holdBackLeap(input);
    T.standoff = STANDOFF + this.outward;
    super.tick(seconds, input);
    T.standoff = STANDOFF;
    this.raiseHands(input);
    if (isOnFoot(this) || this.mode === "swim") this.hasLeapt = false;
    const rising = isOnFoot(this) ? this.lifted / seconds : 0;
    if (wasOnFoot && isOnFoot(this)) ease.v -= rising - this.rising;
    this.rising = rising;
    PA.spring(ease, 0, EASE + EASE_PER_METRE * Math.abs(ease.x), 1, seconds);
    this.camStep += ease.x;
    this.holdHeadOff(seconds);
  }

  /** How much further off the wall they hang than they would, to get up past a stone over their head. */
  private outward = 0;

  /** The body keeps far enough from rock for the head to be clear of it. */
  private holdHeadOff(seconds: number) {
    this.outward = Math.max(0, this.outward - COMES_IN * seconds);
    if (this.mode === "dead" || this.mode === "mantle") return;
    const { eye, vel } = this;
    const head = { ...eye };
    this.hills.skin.clear(head, HEAD);
    const [x, up, z] = [head.x - eye.x, head.y - eye.y, head.z - eye.z];
    const onFoot = isOnFoot(this);
    if (onFoot && Math.abs(up) > Math.hypot(x, z)) return; // a roof: they stoop under it
    const y = onFoot ? 0 : up;
    const far = Math.hypot(x, y, z);
    if (far < 1e-4) return;
    if (this.mode === "hang" && this.moveUp && y < 0) this.outward = Math.min(MOST_OUTWARD, this.outward + (GOES_OUT + COMES_IN) * seconds);
    this.moveCollide(x, y, z, false, this.moved);
    this.syncEye();
    const into = Math.min(0, (vel.x * x + vel.y * y + vel.z * z) / far);
    vel.x -= (x / far) * into;
    vel.y -= (y / far) * into;
    vel.z -= (z / far) * into;
  }

  override updateArming(input: RigInput) {
    this.hands.forEach((hand, index) => {
      if (hand.state === "free" && input.grabPressed[index]) hand.gropedAt = this.time;
    });
    super.updateArming(input);
  }

  /** A hand that does not get to what it was sent for gropes too. */
  override updateHands(seconds: number, input: RigInput) {
    const reaching = this.hands.filter(({ state }) => state === "reach");
    super.updateHands(seconds, input);
    for (const hand of reaching) if (hand.state === "free") hand.gropedAt = this.time;
  }

  /** A hand that found nothing gropes, whatever the body does, and then stays up until it or the body is needed. On a wall any free
   * hand does. */
  private raiseHands({ letGo, crouchPressed, ...input }: RigInput) {
    const onWall = this.mode === "hang";
    const isLetGo = letGo || crouchPressed;
    // what was only free on a wall goes down with them when they leave it
    const canStayUp = this.isStrolling(input) && !isLetGo && !this.wasOnWall;
    const hasHandsFree = this.mode !== "mantle" && this.mode !== "dead";
    for (const hand of this.hands) {
      const isEmpty = hand.state === "free" && hasHandsFree && (onWall || !hand.laden);
      const isStillSent = hand.gropedAt != null && (hand.armed || this.time - hand.gropedAt < GROPE_SECONDS);
      const isGroping = isEmpty && !isLetGo && isStillSent;
      if (!isGroping) hand.gropedAt = null;
      hand.raised = isEmpty && (isGroping || onWall || (canStayUp && !!hand.raised));
    }
    this.wasOnWall = onWall;
  }
  private wasOnWall = false;

  private isStrolling({ run, mx, mz }: Pick<RigInput, "run" | "mx" | "mz">): boolean {
    const isDropping = !this.onGround && (this.jumping || this.airTime > STEP_DOWN_SECONDS);
    return this.mode === "loco" && !isDropping && !this.sliding && !(run && (mx || mz));
  }

  override reset(at: Parameters<BlockClimber["reset"]>[0]) {
    super.reset(at);
    for (const hand of this.hands) Object.assign(hand, { raised: false, gropedAt: null });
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
    const move = () => rig.moveCollide.call(this, dx, dy, dz, allowStep, res);
    const { x, z } = this.pos;
    const face = this.mode === "wallrun" && this.wr?.face;
    if (face) this.hills.skimming(this.pos, face, move);
    else move();
    const { pos } = this;
    let ground = this.hills.floor(pos.x, pos.z, pos.y);
    if (pos.y >= ground) return;
    const before = Math.max(pos.y, this.hills.floor(x, z, pos.y)); // not from as far under it as a fall has taken them
    if (ground - before > SHEER * Math.hypot(pos.x - x, pos.z - z) + 0.01) {
      // as at a wall: the hill is not to be got up by leaping into it
      Object.assign(pos, { x, z });
      res.hx = res.hz = true;
      ground = this.hills.floor(x, z, pos.y);
      if (pos.y >= ground) return;
    }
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
