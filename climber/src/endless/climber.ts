import { approach, clamp, distance, lerp } from "@/lib/math";
import { BlockClimber } from "../climber/blockClimber";
import { aimedHold } from "./aim";
import { isOnFoot, otherHand, PA, type Point, type RigHand, type RigHold, type RigInput, type RigLedge, type RigLip, type StandSpot, type WrittenHold } from "../climber/pa";
import { isCrimp, isGone, leanOf, type Ground } from "./ground";
import { BUILT, HEAD } from "./head";
import { leanTo } from "./lean";
import { acrossOf, alongOf, sightOn } from "./sight";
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

/** The climbing game's holds are rails and rows of pockets. Stones here lie anyhow: a hand that shuffles along unasked may go
 * a little past the other. One that is sent goes further (`aim.ts`). */
T.noCross = 0.25;
/** As far from its shoulder as a hand gets when they stand on their toes: sent a few centimetres further, it often does not hold. */
T.groundReach = 0.95;
/** A hold this near to where one was is that one, in metres. */
const SAME_HOLD = 0.005;
type HowToFind = [quiet?: boolean, preview?: boolean, nearest?: boolean];

/** Pulling for so many seconds and no higher for it, they are as high as they will get. It is longer than a heave takes to gather. */
const STAYS_RISEN = 0.5;
/** Pulling up under a stone that stands out, they lean out round it: so far at most, and how fast out and back in again, in metres a second. */
const STANDOFF = T.standoff;
const MOST_OUTWARD = 0.35;
const GOES_OUT = 0.5;
const COMES_IN = 0.15;
/** Rock against the head moves the body off it no faster than this, in metres a second; what is left the view makes up for. */
const PUSHED_A_SECOND = 1.5;
const CLEAR_ENOUGH = 1e-4;
/** How far the head stoops under a roof, tried in such steps, and how fast. */
const MOST_STOOP = 0.3;
const STOOP_STEP = 0.05;
const STOOPS_A_SECOND = 1.5;
/** So many seconds before they are under it. */
const LOOKS_AHEAD = 0.12;
/** Slower than this a body is held, not pulled up. */
const RISING = 0.05;

/** The tops of rocks here lean and are built of steps, and some are the hill itself. Feet will do with this much rise and
 * fall under them, in metres, if most of the ground under them is that level; and as little as so far below the edge. */
const UNEVEN = { rock: 0.24, roof: 0.45 };
const MOST_UNDERFOOT = 6;
const BELOW_EDGE = 0.3;
/** How much further under the feet of somebody crouched on a roof its eave may be than a lip of rock. */
const EAVE_BELOW = 0.2;
/** How much further than an arm is long they get to it, bending down. */
const BENDS_DOWN = 0.4;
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
/** How far to either side of them the slope is felt, in metres. */
const FELT_SLOPE = 0.45;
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

/** Of two rises, one behind and one ahead, what both have in common: a hill goes on as it came, and a beast's back is on
 * one side only. Where there is no hill on one side, as at the brink of a pit, the other will do. */
function gentler(behind: number | null, ahead: number | null): number {
  if (behind === null || ahead === null) return behind ?? ahead ?? 0;
  if (behind * ahead <= 0) return 0;
  return Math.abs(behind) < Math.abs(ahead) ? behind : ahead;
}

type Move = { hx: boolean; hz: boolean; hy: number };
type Inner = {
  moveCollide(dx: number, dy: number, dz: number, allowStep: boolean, res: Move): void;
  probeDown(most: number): number;
  enterSwim(): void;
};

/** The climber on open hills: feet follow the ground's own slope, and steep ground is hard to climb and harder to come
 * down. What they climb by hand is the boxes, as anywhere. */
export class HillClimber extends BlockClimber {
  /** The rig's own search leaves a hand at the middle of a short edge, and to one side of where they look on a long one. Here
   * it goes to the very spot, except to let oneself down over a lip. What is found is what is marked, so there is nothing more
   * to find for the rig when it asks again for whatever is nearest. */
  override findGrip(hand: RigHand, ...[, , isNearest]: HowToFind): RigHold | null {
    if (this.exhausted || isNearest) return null;
    if (this.crouched && isOnFoot(this)) return this.findLip(hand);
    return aimedHold(this, hand) ?? this.besideOnLip(hand);
  }

  private findLip(hand: RigHand): RigHold | null {
    const { x, y, z } = this.pos;
    const isEave = this.hills.isRoofAt(x, y, z);
    const lip = this.findLowering(hand) ?? (isEave ? this.findEave(hand) : null);
    return lip && { ...lip, isLip: true, isEave };
  }

  /** On a roof the edge is further below the feet than the rig looks for one. */
  private findEave(hand: RigHand): RigHold | null {
    const { pos } = this;
    pos.y -= EAVE_BELOW;
    const eave = this.findLowering(hand);
    pos.y += EAVE_BELOW;
    return eave;
  }

  /** Let down over a lip, they look away from the rock. The second hand goes beside the first. */
  private besideOnLip(hand: RigHand): RigHold | null {
    const { hold } = otherHand(this, hand);
    const looksAway = this.fh.x * this.hn.x + this.fh.z * this.hn.z > 0.2;
    return hold?.isLip && this.mode === "hang" && looksAway ? aimedHold(this, hand, sightOn(this.eye, hold)) : null;
  }

  /** Stones lie askew in boxes that do not: a spot along one is on the line of its own edge. */
  override edgeX(edge: RigLedge, at: number): number {
    return edge.alongZ ? edge.e + leanOf(edge, at) : at;
  }

  override edgeZ(edge: RigLedge, at: number): number {
    return edge.alongZ ? at : edge.e + leanOf(edge, at);
  }

  /** What a hand held when it was written down, found again on its edge. */
  override holdAt(was: WrittenHold): RigHold | null {
    const { x, y, z, nx, nz, isLip } = was;
    for (const edge of this.hills.ledgesNear(x, z, 0.3, [], y - SAME_HOLD, y + SAME_HOLD)) {
      const hold = this.makeHold(edge, clamp(alongOf(edge, was), edge.lo, edge.hi));
      if (edge.nx === nx && edge.nz === nz && distance(hold, was) < SAME_HOLD) return { ...hold, isLip };
    }
    return null;
  }

  override snapshot() {
    const written = super.snapshot();
    written.hands.forEach(({ hold }, index) => hold && this.hands[index].hold?.isLip && Object.assign(hold, { isLip: true }));
    return written;
  }

  /** The body is moved to see that there is room for it (`canLeanTo`), and is not turned to face the hold. */
  override roomBelow(...at: Parameters<InstanceType<typeof PA.Player>["roomBelow"]>): boolean {
    return this.mode === "hang" || super.roomBelow(...at);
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
    const ground = this.hills;
    const uneven = ground.isRoofAt(px, py, pz) ? UNEVEN.roof : UNEVEN.rock;
    const most = py + Math.max(up, BELOW_EDGE) + uneven;
    let crouched: StandSpot | null = null;
    for (const inward of SPOTS_IN) {
      if (inward < back) continue;
      for (const along of SPOTS_ALONG) {
        const [x, z] = [px - nx * inward - nz * along, pz - nz * inward + nx * along];
        const tops = FEET.map(([dx, dz]) => ground.topAt(x + dx, z + dz, py - BELOW_EDGE - uneven, most));
        const y = Math.max(...tops);
        if (y === Infinity || y < py - BELOW_EDGE || tops.filter((top) => top > y - uneven).length < MOST_UNDERFOOT) continue;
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

  /** It is on the line of its own edge, and told in numbers only, for it is written down in a snapshot. */
  override mantleHand(over: object, hand: RigHand) {
    const lip = super.mantleHand(over, hand);
    const hold = lip && !lip.held && this.holdOnBox(lip);
    if (!hold) return lip;
    const { x, y, z, nx, nz } = hold;
    return { x, y, z, nx, nz };
  }

  /** The hold at a spot that the rig has put on the side of an edge's box, as if no stone lay askew. */
  holdOnBox({ x, y, z, nx, nz }: RigLip): RigHold | null {
    const edge = this.hills.ledgesNear(x, z, 0.1, [], y, y).find((near) => near.nx === nx && near.nz === nz && acrossOf(near, { x, y, z }) === near.e);
    return edge ? this.makeHold(edge, alongOf(edge, { x, y, z })) : null;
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
    const here = this.hills.hillside(x, z, y);
    if (here === null || y > here + 0.06) return { x: 0, z: 0 };
    const rise = (dx: number, dz: number, run: number) => {
      const there = this.hills.hillside(x + dx, z + dz, y);
      return there === null ? null : (there - here) / run;
    };
    const along = (dx: number, dz: number) => gentler(rise(-dx, -dz, -FELT_SLOPE), rise(dx, dz, FELT_SLOPE));
    return { x: along(FELT_SLOPE, 0), z: along(0, FELT_SLOPE) };
  }

  override tick(seconds: number, input: RigInput) {
    const { ease } = this;
    const wasOnFoot = isOnFoot(this);
    this.lifted = 0;
    this.holdBackLeap(input);
    super.tick(seconds, input);
    this.raiseHands(input);
    if (isOnFoot(this) || this.mode === "swim") this.hasLeapt = false;
    const rising = isOnFoot(this) ? this.lifted / seconds : 0;
    if (wasOnFoot && isOnFoot(this)) ease.v -= rising - this.rising;
    this.rising = rising;
    PA.spring(ease, 0, EASE + EASE_PER_METRE * Math.abs(ease.x), 1, seconds);
    this.camStep += ease.x;
    this.keepHeadClear(seconds);
  }

  /** Only the body is moved further off the wall: what a hand can have is reckoned as ever, for it is marked by that too. */
  override tickHang(seconds: number, input: RigInput) {
    T.standoff = STANDOFF + this.outward;
    super.tickHang(seconds, input);
    T.standoff = STANDOFF;
  }

  /** How much further off the wall they hang than they would, to get up past a stone over their head. */
  private outward = 0;

  /** How much lower than they would they hold their head, under a low roof. */
  stoop = 0;

  /** The head stoops under a roof or a beam if that will do; or else the body keeps far enough off rock for it to be clear. What people
   * built never moves the body but by its boxes. */
  private keepHeadClear(seconds: number) {
    const way = this.canBePushed() ? this.wayOffRock() : null;
    const { eye } = this;
    const low = isOnFoot(this) && (way || this.isUnderSomething(eye)) ? this.roomToStoop(eye) : null;
    this.stoop = approach(this.stoop, Math.max(low ?? 0, this.stoopAhead()), STOOPS_A_SECOND * seconds);
    this.camStep -= this.stoop;
    this.leanOutRound(!!way && way.y < 0, seconds);
    if (!way || low !== null) return;
    this.pushOffRock(way, seconds);
    this.stopMovingAgainst(way);
  }

  /** Over a lip the body goes its own way, and out of boxes by another. */
  private canBePushed(): boolean {
    return this.mode !== "dead" && this.mode !== "mantle" && !this.isMakingRoom;
  }

  /** From where the head is to where it would be clear; nothing if it is, or if there is no such place. */
  private wayOffRock(): Point | null {
    const { eye } = this;
    const head = { ...eye };
    if (!this.hills.skin.clear(head, HEAD, 0)) return null;
    const way = { x: head.x - eye.x, y: isOnFoot(this) ? 0 : head.y - eye.y, z: head.z - eye.z };
    return Math.hypot(way.x, way.y, way.z) < CLEAR_ENOUGH ? null : way;
  }

  /** Whether the head is in a roof, perhaps so deep that `clear` no longer feels it, or what people built is close over it. */
  private isUnderSomething({ x, y, z }: Point): boolean {
    const { skin } = this.hills;
    if (skin.along(x, y - MOST_STOOP, z, 0, MOST_STOOP, 0) < 1) return true;
    const head = { x, y, z };
    skin.clear(head, 0, BUILT);
    return head.y < y - CLEAR_ENOUGH;
  }

  /** How low the head is to be for what they are about to walk under. */
  private stoopAhead(): number {
    if (!isOnFoot(this)) return 0;
    const { eye, vel } = this;
    const ahead = { x: eye.x + vel.x * LOOKS_AHEAD, y: eye.y, z: eye.z + vel.z * LOOKS_AHEAD };
    return (this.isUnderSomething(ahead) && this.roomToStoop(ahead)) || 0;
  }

  /** How little lower the head need be there; nothing if even as low as it goes there is something at it. */
  private roomToStoop(at: Point): number | null {
    let low: number | null = null;
    for (let by = MOST_STOOP; by > 0 && this.isClearBelow(at, by); by -= STOOP_STEP) low = by;
    return low;
  }

  private isClearBelow({ x, y, z }: Point, by: number): boolean {
    const head = { x, y: y - by, z };
    return this.hills.skin.clear(head, HEAD, BUILT) && distance(head, { x, y: y - by, z }) < CLEAR_ENOUGH;
  }

  private leanOutRound(isUnderStone: boolean, seconds: number) {
    const isHeldDown = this.mode === "hang" && this.moveUp && isUnderStone;
    this.outward = clamp(this.outward + (isHeldDown ? GOES_OUT : -COMES_IN) * seconds, 0, MOST_OUTWARD);
  }

  private pushOffRock({ x, y, z }: Point, seconds: number) {
    const share = Math.min(1, (PUSHED_A_SECOND * seconds) / Math.hypot(x, y, z));
    this.moveCollide(x * share, y * share, z * share, false, this.moved);
    this.syncEye();
  }

  private stopMovingAgainst({ x, y, z }: Point) {
    const { vel } = this;
    const against = Math.min(0, vel.x * x + vel.y * y + vel.z * z) / (x * x + y * y + z * z);
    Object.assign(vel, { x: vel.x - x * against, y: vel.y - y * against, z: vel.z - z * against });
  }

  override updateArming(input: RigInput) {
    this.hands.forEach((hand, index) => {
      if (hand.state === "free" && input.grabPressed[index]) hand.gropedAt = this.time;
    });
    super.updateArming(input);
  }

  /** A hand that does not get to what it was sent for gropes too. Crouched on a roof, one bends down to its eave, which is further off than an arm is long. */
  override updateHands(seconds: number, input: RigInput) {
    const reaching = this.hands.filter(({ state }) => state === "reach");
    const { armLen } = T;
    if (isOnFoot(this) && reaching.some(({ hold }) => hold?.isEave)) T.armLen += BENDS_DOWN;
    super.updateHands(seconds, input);
    T.armLen = armLen;
    for (const hand of reaching) if (hand.state === "free") hand.gropedAt = this.time;
    if (this.mode === "hang") this.forgetMisses();
  }

  /** On a wall a click is for what is looked at then, not for what comes before the eye while the hand still gropes. */
  private forgetMisses() {
    for (const hand of this.hands) if (hand.state === "free" && hand.cool <= 0) hand.armed = false;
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
    this.outward = this.stoop = 0;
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
    const groundBefore = this.hills.floor(x, z, pos.y);
    const from = Math.max(pos.y, groundBefore); // not from as far under it as a fall has taken them
    const isOffRock = this.hills.hillside(x, z, pos.y) === null; // where boxes say what is solid, on to where the hill does
    const isStep = allowStep && isOffRock && ground - pos.y <= T.stepH;
    if (!isStep && ground - from > SHEER * Math.hypot(pos.x - x, pos.z - z) + 0.01) {
      // as at a wall: the hill is not to be got up by leaping into it
      Object.assign(pos, { x, z });
      res.hx = res.hz = true;
      ground = groundBefore;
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
