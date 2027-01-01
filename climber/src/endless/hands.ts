import { Quaternion, Vector3, type PerspectiveCamera } from "three";
import { clamp, easeInOut, smoothstep } from "@/lib/math";
import { PA, type RigArm, type RigBody, type RigHand, type RigHold, type RigLip, type RigView } from "../climber/pa";
import { slantOn } from "./ground";

/** How far a wrist can be from its shoulder, in metres: at most, at most when the shoulder goes after it, and at least. */
const ARM = 0.59;
const STRAIN = 0.69;
const LEAST = 0.22;
/** How far from a wrist the knuckles are, and the tips of the fingers. */
const KNUCKLE = 0.09;
const HAND = 0.19;

/** A hand gropes for what is looked at, or for a spot this far off in the same line. */
const AS_IF_AT = 1.1;
/** How far its pats go out and back, from side to side and up and down, in metres, and how quick they are. */
const PAT = { deep: 0.07, wide: 0.06, high: 0.03, rate: 15 };
/** It is always somewhat before the body, and not too far past it, as a share of its way. */
const SOMEWHAT_BEFORE = 0.25;
const SOMEWHAT_PAST = 0.6;

/** A hand waits with its knuckles just over the bottom edge of the view, on its own side: where that is, from the middle of the
 * view to its edges; how far off, in metres; and how far from the middle at least, or in a narrow view the two would cross. */
const WAITS = { x: 0.45, y: -0.9, away: 0.5, apart: 0.085 };
/** How far its fingers are tipped up from where one looks, but never further down than this; and how far round they go from the
 * way the body faces. */
const TIP = 0.75;
const LEAST_TIP = -0.3;
const MOST_ROUND = 1.3;
/** It goes no further back than this before its shoulder, or level with it as one looks down at one's feet; nor further past it than
 * this to the other side. */
const BEFORE = 0.1;
const ACROSS = 0.45;
/** How much of a turn of the head it makes at once; the rest it catches up with. */
const TURNS_WITH_LOOK = 0.75;
const NO_TURN = new Quaternion();

/** For so many seconds a hand is on its way from where it was to what it does next, and when it is sent for something. */
const EASE_SECONDS = 0.28;
const LUNGE_SECONDS = 0.18;

/** What a hand is about. The rig looks after those that hold on to something, or swing with the body. */
type Doing = "holds" | "swings" | "gropes" | "waits" | "waits, seen from behind";
type Memory = {
  doing: Doing;
  /** Where it was to be, from its shoulder; how far that was from what it does now; and how much of that still shows. */
  at: Vector3;
  gap: Vector3;
  easing: number;
  /** What it gropes for, from the eye: a body at a run would soon be past the spot itself. And when it was sent. */
  sought: Vector3;
  sentAt: number;
};
const memory = (): Memory => ({ doing: "swings", at: new Vector3(), gap: new Vector3(), easing: 0, sought: new Vector3(), sentAt: NaN });

/** The rig's hands, on stones that lie askew, and empty ones as this game has them. The climber holds every edge as if it faced
 * along x or z; the hand is drawn square to the stone itself. An empty hand that finds nothing gropes, and then waits in view. */
export class AskewHands extends PA.Hands {
  private seen!: RigView;
  private readonly memories = { [-1]: memory(), 1: memory() };
  private readonly way = new Vector3();
  private readonly off = new Vector3();
  private readonly looked = new Quaternion();
  private readonly turned = new Quaternion();

  override update(seconds: number, view: RigView) {
    this.seen = view;
    this.turned.copy(view.cam.quaternion).multiply(this.looked.invert());
    this.looked.copy(view.cam.quaternion);
    this.turned.slerp(NO_TURN, 1 - TURNS_WITH_LOOK);
    super.update(seconds, view);
  }

  override raise(hand: RigArm, { gropedAt }: RigHand, body: RigBody, shoulder: Vector3, at: Vector3, turn: Quaternion) {
    if (gropedAt != null) this.grope(hand, gropedAt, shoulder, at, turn);
    else if (this.seen.first) this.wait(hand, shoulder, at, turn);
    else this.ready(hand, body, shoulder, hand.side, at, turn);
  }

  /** Between one thing and another a raised hand goes gently, however far it is. */
  override ease(hand: RigArm, { raised, gropedAt }: RigHand, shoulder: Vector3, isHeld: boolean, seconds: number) {
    const was = this.memories[hand.side];
    const raisedTo = gropedAt != null ? "gropes" : this.seen.first ? "waits" : "waits, seen from behind";
    const doing = isHeld ? "holds" : raised ? raisedTo : "swings";
    const at = hand.tpos;
    if (doing !== was.doing) {
      const isOurs = !isHeld && (raised || was.doing.startsWith("waits") || was.doing === "gropes");
      was.gap.copy(was.at).add(shoulder).sub(at);
      Object.assign(was, { doing, easing: isOurs ? 1 : 0 });
    }
    was.easing = Math.max(0, was.easing - seconds / (doing === "gropes" ? LUNGE_SECONDS : EASE_SECONDS));
    at.addScaledVector(was.gap, easeInOut(was.easing));
    was.at.copy(isHeld ? hand.pos : at).sub(shoulder);
  }

  /** Out as far as the arm goes, or the rock lets it, patting about for a hold and clutching at nothing. */
  private grope(hand: RigArm, sentAt: number, shoulder: Vector3, at: Vector3, turn: Quaternion) {
    const { side } = hand;
    const way = this.wayTo(this.soughtSince(sentAt, side), side, shoulder);
    const beat = (this.seen.player.time - sentAt) * PAT.rate;
    const pat = Math.sin(beat);
    const reach = Math.min(STRAIN, this.clearAhead(shoulder, way) - HAND + 0.03);
    at.copy(shoulder).addScaledVector(way, Math.max(LEAST, reach - PAT.deep * (0.5 - 0.5 * pat)));
    at.addScaledVector(this.br, PAT.wide * Math.sin(beat * 0.6 + side)).y += PAT.high * Math.sin(beat * 0.8);
    const level = Math.hypot(way.x, way.z) || 1;
    this.palmQuat(way.x / level, way.z / level, Math.atan2(way.y, level) + 0.2 - 0.25 * pat, -side * 0.15, turn);
    hand.aim(PA.HAND_POSES.reach, PA.HAND_POSES.loose, 0.3 - 0.3 * pat);
  }

  /** What was looked at when a hand was sent, as far from the eye as it was then. */
  private soughtSince(sentAt: number, side: -1 | 1): Vector3 {
    const was = this.memories[side];
    if (was.sentAt === sentAt) return was.sought;
    const { aim, eye, fwd } = this.seen;
    was.sentAt = sentAt;
    return was.sought.copy(aim).addScaledVector(fwd, Math.min(AS_IF_AT, this.clearAhead(aim, fwd))).sub(eye);
  }

  /** From a shoulder toward a spot so far from the eye, but before the body and not too far past it. */
  private wayTo(spot: Vector3, side: number, shoulder: Vector3): Vector3 {
    const way = this.way.copy(spot).add(this.seen.eye).sub(shoulder).normalize();
    way.addScaledVector(this.bf, Math.max(0, SOMEWHAT_BEFORE - way.dot(this.bf)));
    return way.addScaledVector(this.br, side * Math.max(0, -SOMEWHAT_PAST - side * way.dot(this.br))).normalize();
  }

  /** Just in view, wherever one looks; where the arm does not go that far, at the end of its reach. */
  private wait(hand: RigArm, shoulder: Vector3, at: Vector3, turn: Quaternion) {
    const { side } = hand;
    const { yaw, pitch, bodyYaw, time } = this.seen;
    this.carryWithLook(hand);
    const round = bodyYaw + clamp(PA.angDiff(bodyYaw, yaw), -MOST_ROUND, MOST_ROUND);
    this.palmQuat(-Math.sin(round), -Math.cos(round), Math.max(LEAST_TIP, pitch + TIP), side * 0.35, turn);
    hand.aim(PA.HAND_POSES.ready, PA.HAND_POSES.relaxed, 0.55 + 0.1 * Math.sin(time * 1.1 + side * 2));
    this.edgeOfView(side, at).sub(this.off.set(0, 0, -KNUCKLE).applyQuaternion(turn)).sub(shoulder);
    at.addScaledVector(this.bf, Math.max(0, BEFORE * smoothstep(-1.5, -1.1, pitch) - at.dot(this.bf)));
    at.addScaledVector(this.br, side * Math.max(0, -ACROSS - side * at.dot(this.br)));
    at.clampLength(0, ARM).add(shoulder);
  }

  private carryWithLook({ pos, quat }: RigArm) {
    const { eye } = this.seen;
    pos.sub(eye).applyQuaternion(this.turned).add(eye);
    quat.premultiply(this.turned);
  }

  /** A spot just over the bottom edge of the view, on one side, short of any rock. */
  private edgeOfView(side: number, at: Vector3): Vector3 {
    const { eye, cam } = this.seen;
    const way = this.way.set(side * WAITS.x, WAITS.y, 0.5).unproject(cam as PerspectiveCamera).sub(cam.position).normalize();
    const away = Math.min(WAITS.away, this.clearAhead(eye, way) - 0.05);
    const right = this.off.set(1, 0, 0).applyQuaternion(cam.quaternion);
    const apart = side * way.dot(right) * away;
    return at.copy(eye).addScaledVector(way, away).addScaledVector(right, side * Math.max(0, WAITS.apart - apart));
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
