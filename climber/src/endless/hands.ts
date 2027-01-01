import { Quaternion, Vector3, type PerspectiveCamera } from "three";
import { PA, type RigArm, type RigHand, type RigHold, type RigLip, type RigView } from "../climber/pa";
import { slantOn } from "./ground";

/** How far from its shoulder a wrist can be, all but the whole arm, and how near. And from a wrist to the knuckles, and to the tips of the fingers, in metres. */
const ARM = 0.59;
const LEAST = 0.22;
/** And when its shoulder goes after it. */
const STRAIN = 0.69;
const KNUCKLE = 0.09;
const HAND = 0.19;

/** A hand sent for what it cannot have tries for so many seconds: toward what is looked at, or a spot this far off in the same line. */
const GROPES = 1;
const AS_IF_AT = 1.1;
/** How far its pats go out and back and from side to side, in metres, and how quick they are. */
const PAT = { deep: 0.07, wide: 0.06, rate: 15 };

/** Then it waits with its knuckles just over the bottom edge of the view, on its own side: where that is, from the middle of the
 * view to its edges, and how far off. */
const WAITS = { x: 0.45, y: -0.9, away: 0.5 };
/** How far its fingers are tipped up from where one looks. */
const TIP = 0.75;
/** A waiting hand is at least so far before its shoulder, and is not held further past it than this to the other side. */
const BEFORE = 0.1;
const ACROSS = 0.45;
/** How much of a turn of the head it makes at once; the rest it catches up with. */
const TURNS_WITH_LOOK = 0.75;

const NO_TURN = new Quaternion();

/** The rig's hands, on stones that lie askew. The climber holds every edge as if it faced along x or z; the hand is drawn
 * square to the stone itself. */
export class AskewHands extends PA.Hands {
  private seen!: RigView;
  private readonly way = new Vector3();
  private readonly knuckle = new Vector3();
  /** What each hand gropes for: what was looked at when it was sent. */
  private readonly sought = { [-1]: { since: NaN, spot: new Vector3() }, 1: { since: NaN, spot: new Vector3() } };
  private readonly looked = new Quaternion();
  private readonly turned = new Quaternion();

  override update(seconds: number, view: RigView) {
    this.seen = view;
    this.turned.copy(view.cam.quaternion).multiply(this.looked.invert());
    this.looked.copy(view.cam.quaternion);
    this.turned.slerp(NO_TURN, 1 - TURNS_WITH_LOOK);
    super.update(seconds, view);
  }

  override raise(hand: RigArm, asked: RigHand, shoulder: Vector3, at: Vector3, turn: Quaternion): boolean {
    const { gropedAt = -Infinity } = asked;
    const since = this.seen.player.time - gropedAt;
    if (since >= GROPES) return this.wait(hand, shoulder, at, turn);
    const sought = this.sought[hand.side];
    if (sought.since !== gropedAt) Object.assign(sought, { since: gropedAt, spot: this.lookedAt() });
    this.grope(hand, since, sought.spot, shoulder, at, turn);
    return true;
  }

  /** Out as far as the arm goes, or the rock lets it, patting about for a hold and clutching at nothing. */
  private grope(hand: RigArm, since: number, spot: Vector3, shoulder: Vector3, at: Vector3, turn: Quaternion) {
    const { side } = hand;
    const way = this.wayTo(spot, side, shoulder);
    const pat = Math.sin(since * PAT.rate);
    const far = Math.max(LEAST, Math.min(STRAIN, this.clearAhead(shoulder, way) - HAND + 0.03) - PAT.deep * (0.5 - 0.5 * pat));
    at.copy(shoulder).addScaledVector(way, far);
    at.addScaledVector(this.br, PAT.wide * Math.sin(since * PAT.rate * 0.6 + side)).y += 0.03 * Math.sin(since * PAT.rate * 0.8);
    const level = Math.hypot(way.x, way.z) || 1;
    this.palmQuat(way.x / level, way.z / level, Math.atan2(way.y, level) + 0.2 - 0.25 * pat, -side * 0.15, turn);
    hand.aim(PA.HAND_POSES.reach, PA.HAND_POSES.loose, 0.3 - 0.3 * pat);
  }

  private lookedAt(): Vector3 {
    const { aim, fwd } = this.seen;
    return aim.clone().addScaledVector(fwd, Math.min(AS_IF_AT, this.clearAhead(aim, fwd)));
  }

  /** From a shoulder toward a spot, but before the body and not too far past it. */
  private wayTo(spot: Vector3, side: number, shoulder: Vector3): Vector3 {
    const way = this.way.copy(spot).sub(shoulder).normalize();
    way.addScaledVector(this.bf, Math.max(0, 0.25 - way.dot(this.bf)));
    return way.addScaledVector(this.br, side * Math.max(0, -0.6 - side * way.dot(this.br))).normalize();
  }

  /** Just in view, wherever one looks, as far as the arm allows. */
  private wait(hand: RigArm, shoulder: Vector3, at: Vector3, turn: Quaternion): boolean {
    const { side } = hand;
    const { eye, cam, fwd, yaw, pitch, time } = this.seen;
    hand.pos.sub(eye).applyQuaternion(this.turned).add(eye);
    hand.quat.premultiply(this.turned);
    const way = this.way.set(side * WAITS.x, WAITS.y, 0.5).unproject(cam as PerspectiveCamera).sub(cam.position).normalize();
    this.palmQuat(-Math.sin(yaw), -Math.cos(yaw), pitch + TIP, side * 0.35, turn);
    hand.aim(PA.HAND_POSES.ready, PA.HAND_POSES.relaxed, 0.55 + 0.1 * Math.sin(time * 1.1 + side * 2));
    at.copy(eye).addScaledVector(way, Math.min(WAITS.away, this.clearAhead(eye, way) - 0.05));
    at.sub(this.knuckle.set(0, 0, -KNUCKLE).applyQuaternion(turn)).sub(shoulder);
    at.addScaledVector(this.bf, Math.max(0, BEFORE - at.dot(this.bf)));
    const isInReach = side * at.dot(this.br) > -ACROSS && fwd.dot(this.bf) > -0.2;
    at.clampLength(0, ARM).add(shoulder);
    return isInReach;
  }

  /** How far that way it is to the first rock or ground, as far as it matters to an arm. */
  private clearAhead({ x, y, z }: Vector3, way: Vector3): number {
    const most = 2;
    return Math.min(1, this.seen.player.world.raycast(x, y, z, way.x * most, way.y * most, way.z * most)) * most;
  }

  override edgeQuat(hold: RigLip, lean: number, roll: number, out: Quaternion) {
    return square(hold, () => super.edgeQuat(hold, lean, roll, out));
  }

  override edgePos(arm: RigArm, hold: RigLip, lean: number, turn: Quaternion, pose: Float32Array, out: Vector3) {
    return square(hold, () => super.edgePos(arm, hold, lean, turn, pose, out));
  }
}

/** Does something with an edge while it faces the way its stone does. */
function square<T>(hold: RigLip, then: () => T): T {
  const slant = "L" in hold && hold.L ? slantOn(hold as RigHold) : 0;
  if (!slant) return then();
  const { nx, nz } = hold;
  const [cos, sin] = [Math.cos(slant), Math.sin(slant)];
  Object.assign(hold, { nx: nx * cos - nz * sin, nz: nx * sin + nz * cos });
  const done = then();
  Object.assign(hold, { nx, nz });
  return done;
}
