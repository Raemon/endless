import { Quaternion, Vector3, type PerspectiveCamera } from "three";
import { clamp, easeInOut, smoothstep } from "@/lib/math";
import { PA, type RigArm, type RigBody, type RigHand, type RigHold, type RigLip, type RigView, type WrittenHold } from "../climber/pa";
import { closeOn, gripOn, leastLean, wristOn, type Grip } from "./grip";
import type { HillClimber } from "./climber";
import type { Ground } from "./ground";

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

/** How long until an edge is felt for again that was not found, in seconds. */
const FEELS_AGAIN = 0.5;
/** The knuckles lie this far askew to an edge at most, in radians. */
const MOST_ASLANT = 0.25;

/** How far a shoulder goes after a hand that holds, beyond what shoulders do, in metres. */
const GIVES = 0.1;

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

/** The rig's hands, on stones that lie askew, and empty ones as this game has them. A hand is drawn on the edge
 * as that is drawn, tilted with it and its fingers closed over it. An empty hand that finds nothing gropes, and then waits in view. */
export class AskewHands extends PA.Hands {
  private seen!: RigView;
  private readonly memories = { [-1]: memory(), 1: memory() };
  private readonly way = new Vector3();
  private readonly off = new Vector3();
  private readonly looked = new Quaternion();
  private readonly turned = new Quaternion();
  private readonly reached = new Vector3();
  private readonly level = new Vector3();
  private readonly untilt = new Quaternion();
  /** Found by what is held, and by that as it is drawn. */
  private readonly grips = new WeakMap<object, Grip & { feltAt: number }>();

  override update(seconds: number, view: RigView) {
    this.seen = view;
    this.turned.copy(view.cam.quaternion).multiply(this.looked.invert());
    this.looked.copy(view.cam.quaternion);
    this.turned.slerp(NO_TURN, 1 - TURNS_WITH_LOOK);
    this.asDrawn(() => super.update(seconds, view));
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

  /** How a hand is on what it holds, or presses on. An edge that was not there to be felt yet is felt for again after a while. */
  private gripOf(hold: WrittenHold, side: -1 | 1): Grip | null {
    const { player } = this.seen;
    const known = this.grips.get(hold);
    if (known && (known.isFelt || player.time - known.feltAt < FEELS_AGAIN)) return known;
    const held = "L" in hold ? (hold as RigHold) : player.holdAt(hold);
    if (!held) return null;
    const grip = { ...gripOn(player.world as Ground, held, side), feltAt: player.time };
    this.grips.set(hold, grip).set(grip.hold, grip);
    return grip;
  }

  /** Does something while whatever is held is where it is drawn. The climber holds every edge as if it were level and faced along x or z. */
  private asDrawn(then: () => void) {
    const { hands, mt } = this.seen.player;
    const was = [hands.map(({ hold }) => hold), mt?.left, mt?.right] as const;
    for (const hand of hands) if (hand.hold) hand.hold = this.gripOf(hand.hold, hand.side)?.hold ?? hand.hold;
    if (mt?.left) mt.left = this.gripOf(mt.left, -1)?.hold ?? mt.left;
    if (mt?.right) mt.right = this.gripOf(mt.right, 1)?.hold ?? mt.right;
    try {
      then();
    } finally {
      hands.forEach((hand, index) => (hand.hold = was[0][index]));
      if (mt) Object.assign(mt, { left: was[1], right: was[2] });
    }
  }

  /** On steep ground a hand goes to the lip of a step, which the rig takes to be as its box is. It is put right before the hand gets there. */
  override plant(...[arm, index, shoulder, ahead, right, side, ...rest]: Parameters<InstanceType<typeof PA.Hands>["plant"]>): boolean {
    const isOn = super.plant(arm, index, shoulder, ahead, right, side, ...rest);
    const lip = arm.plant?.lip;
    if (!lip || this.grips.has(lip)) return isOn;
    const hold = (this.seen.player as HillClimber).holdOnBox(lip);
    const grip = hold && this.gripOf(hold, side);
    if (grip) Object.assign(arm.plant!, { lip: grip.hold, x: grip.hold.x, y: grip.hold.y, z: grip.hold.z });
    return isOn;
  }

  override edgeQuat(hold: RigLip, lean: number, roll: number, out: Quaternion) {
    super.edgeQuat(hold, lean, roll, out);
    const grip = this.grips.get(hold);
    return grip ? out.premultiply(grip.tilt) : out;
  }

  override edgePos(arm: RigArm, hold: RigLip, lean: number, turn: Quaternion, pose: Float32Array, out: Vector3) {
    const grip = this.grips.get(hold);
    return grip ? wristOn(grip, arm, turn, pose, out) : super.edgePos(arm, hold, lean, turn, pose, out);
  }

  /** The palm is clear of what is under the edge. */
  override leanFor(hold: RigLip, forearm: Vector3, most?: number) {
    const grip = this.grips.get(hold);
    const lean = super.leanFor(hold, this.asIfLevel(grip, forearm), most);
    return grip ? Math.max(lean, leastLean(grip)) : lean;
  }

  /** The knuckles are in line with the edge, or nearly: the wrist is what turns toward the forearm. */
  override rollFor(hold: RigLip, forearm: Vector3) {
    const grip = this.grips.get(hold);
    const roll = super.rollFor(hold, this.asIfLevel(grip, forearm));
    return grip ? clamp(roll, -MOST_ASLANT, MOST_ASLANT) : roll;
  }

  /** A hand that holds is on its hold: where the body does not bring the arm quite so far, the shoulder gives. */
  override arm(arm: RigArm, index: number, shoulder: Vector3, turn: Quaternion, how: { held: boolean }) {
    const hold = this.reached.copy(arm.pos);
    super.arm(arm, index, shoulder, turn, how);
    const short = hold.distanceTo(arm.pos);
    if (!how.held || short < 1e-4 || short > GIVES) return;
    shoulder.add(hold).sub(arm.pos);
    arm.pos.copy(hold);
    this.bones(arm, index, shoulder);
  }

  private asIfLevel(grip: Grip | undefined, forearm: Vector3): Vector3 {
    return grip ? this.level.copy(forearm).applyQuaternion(this.untilt.copy(grip.tilt).invert()) : forearm;
  }

  override gripPose(arm: RigArm, hold: RigLip, lean: number) {
    const pose = super.gripPose(arm, hold, lean);
    const grip = this.grips.get(hold);
    // one that holds on is turned as far as its wrist lets it be
    if (grip) closeOn(grip, arm, arm.anchor === hold ? arm.quat : arm.tquat, pose);
    return pose;
  }
}
