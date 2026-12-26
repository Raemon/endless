import { Euler, Matrix4, Quaternion, Vector3 } from "three";
import { blendFingers, blendThumb } from "@/lib/handMesh";
import { clamp, smoothstep } from "@/lib/math";
import { scale, type V3 } from "@/lib/rig";
import type { CarriedHands } from "./carriedHands";
import { GripManner, turnToFit } from "./gripManner";
import { OPEN_FINGERS, OPEN_THUMB, TAPPING_FINGERS, TAPPING_THUMB, type HeldOut } from "./heldOut";
import { METRES_PER_BLOCK } from "./metres";
import type { RigArm, RigLip, RigPlayer, RigView } from "./pa";
import { bendsOf, setBends, type Bends } from "./rigFingers";

/** The hands keep their place under a view tipped no further than this, down and up. */
const TIPPED_WITH_VIEW = [-0.3, 0.6];
/** A tap reaches what it touches this long after it starts, and is back this long after it starts. */
const TAP_TOUCHES_AT = 0.11;
const TAP_ENDS_AT = 0.32;
/** From the wrist to the fingertips as they tap, in metres. */
const TAPPING_LENGTH = 0.17;
/** Letting go, a hand opens and lifts off, in metres. */
const LET_GO_SECONDS = 0.3;
const LET_GO_LIFT = 0.047;
/** The fingers take this long to go over from one thing they do to the next. */
const CHANGE_SECONDS = 0.12;

/** Where a hand is wanted: its wrist and its turn, and how its fingers are bent. */
type Wanted = Bends & { wrist: Vector3; turn: Quaternion };
type Pull = { to: Wanted; share: number };

/** One of the climber's hands with funwalking's manner. */
export class LivelyHand {
  private grip: GripManner | null = null;
  private sinceLetGo = Infinity;
  private wasGripping = false;
  private tapping: { point: Vector3; seconds: number } | null = null;
  /** What an empty hand is drawn toward, one after another, each by its share; and how far it is lifted. */
  private pulls: Pull[] = [];
  private lift = 0;
  /** Where the rig itself has the hand, to go on from while another place is shown. */
  private readonly rigPlace = { pos: new Vector3(), quat: new Quaternion(), isKept: false };
  private lip: { at: RigLip; turn: number } | null = null;
  private drawn: Bends | null = null;
  private change = { doing: "", grip: null as GripManner | null, from: null as Bends | null, seconds: 0 };

  constructor(
    private readonly arm: RigArm,
    private readonly index: number,
  ) {}

  tap(point: Vector3) {
    this.tapping ??= { point, seconds: 0 };
  }

  /** Before the rig poses the hand; says whether a tap touches at this moment. */
  prepare(view: RigView, carried: CarriedHands, seconds: number): boolean {
    this.noticeHold(view.player, seconds);
    this.noticeLip(view.player);
    const isTouching = this.advanceTap(seconds);
    const isOurs = view.player.hands[this.index].state === "free" && this.lip === null;
    if (isOurs && this.rigPlace.isKept) {
      this.arm.pos.copy(this.rigPlace.pos);
      this.arm.quat.copy(this.rigPlace.quat);
    }
    this.pulls = isOurs ? this.pullsNow(view, carried) : [];
    this.lift = isOurs ? LET_GO_LIFT * this.lettingGo() : 0;
    return isTouching;
  }

  /** Takes an empty hand from where the rig has it to where it is wanted; says whether it is moved at all. */
  move(): boolean {
    const { arm, pulls, lift, rigPlace } = this;
    rigPlace.isKept = pulls.length > 0 || lift > 0;
    if (!rigPlace.isKept) return false;
    rigPlace.pos.copy(arm.pos);
    rigPlace.quat.copy(arm.quat);
    arm.pos.y += lift;
    for (const { to, share } of pulls) {
      arm.pos.lerp(to.wrist, share);
      arm.quat.slerp(to.turn, share);
    }
    return true;
  }

  /** How far the hand is from an edge it has hold of or is reaching for, while its fingers find it. */
  offsetFrom(hold: RigLip): { out: number; up: number } | null {
    return this.grip?.hold === hold ? this.grip.offset() : null;
  }

  /** How far the hand is turned along a lip it presses down on. */
  turnAlong(lip: RigLip): number {
    return this.lip?.at === lip ? -this.arm.side * this.lip.turn : 0;
  }

  /** After the rig has posed it: how the fingers are bent, going over smoothly from what they did before. */
  bend(player: RigPlayer, seconds: number) {
    let bends = bendsOf(this.arm);
    for (const { to, share } of this.pulls) bends = blendBends(bends, to, share);
    if (this.grip) bends.fingers = this.grip.bendOntoEdge(bends.fingers, this.closed(player), seconds);
    bends = blendBends(bends, { fingers: OPEN_FINGERS, thumb: OPEN_THUMB }, this.openness(player));
    this.drawn = this.goOverTo(bends, `${player.hands[this.index].state} ${player.mode}`, seconds);
    setBends(this.arm, this.drawn);
  }

  private goOverTo(bends: Bends, doing: string, seconds: number): Bends {
    const { change, grip } = this;
    if (doing !== change.doing || grip !== change.grip) this.change = { doing, grip, from: this.drawn, seconds: 0 };
    this.change.seconds += seconds;
    const { from } = this.change;
    return from ? blendBends(from, bends, smoothstep(0, 1, this.change.seconds / CHANGE_SECONDS)) : bends;
  }

  private noticeHold(player: RigPlayer, seconds: number) {
    const { state, hold } = player.hands[this.index];
    if (!hold) this.grip = null;
    else if (this.grip?.hold !== hold) this.grip = new GripManner(hold, this.arm, player.world);
    const isGripping = state === "grip";
    if (isGripping) this.grip?.advance(seconds, player);
    this.sinceLetGo = this.wasGripping && !isGripping ? 0 : this.sinceLetGo + seconds;
    this.wasGripping = isGripping;
  }

  /** Going over a lip, the hand presses on its own part of it, if it has one. */
  private noticeLip({ mode, mt, world }: RigPlayer) {
    const at = mode === "mantle" && mt?.brace ? (this.arm.side < 0 ? mt.left : mt.right) : null;
    if (at === (this.lip?.at ?? null)) return;
    this.lip = at && { at, turn: turnToFit(at, world) };
  }

  private advanceTap(seconds: number): boolean {
    const { tapping } = this;
    if (!tapping) return false;
    const before = tapping.seconds;
    tapping.seconds += seconds;
    if (tapping.seconds >= TAP_ENDS_AT) this.tapping = null;
    return before < TAP_TOUCHES_AT && tapping.seconds >= TAP_TOUCHES_AT;
  }

  private pullsNow(view: RigView, carried: CarriedHands): Pull[] {
    const { side } = this.arm;
    const pulls: Pull[] = [];
    const share = carried.shareOf(this.index);
    if (share > 0) pulls.push({ to: asSeen(carried.poseOf(this.index, side), side, view), share });
    const { tapping } = this;
    if (tapping) pulls.push({ to: tappingAt(tapping.point, view), share: outAndBack(tapping.seconds) });
    return pulls;
  }

  private closed({ hands }: RigPlayer): number {
    const { state, rt, rdur } = hands[this.index];
    return state === "reach" ? smoothstep(0.62, 1, rt / rdur) : 1;
  }

  /** The fingers open on the way to a hold, as they let go, and as the hand turns from hanging on a lip to pressing. */
  private openness(player: RigPlayer): number {
    const { state, rt, rdur, side } = player.hands[this.index];
    if (state === "reach") return smoothstep(0, 0.45, rt / rdur) * (1 - this.closed(player));
    const { mt } = player;
    if (!this.lip || !mt?.deep) return 0.8 * this.lettingGo();
    const later = side === mt.lead ? 0.06 : 0;
    return 0.6 * Math.sin(Math.PI * smoothstep(0.31 + later, 0.57 + later, mt.t / mt.dur));
  }

  /** From 0 as the hand lets go, up to 1 and back to 0. */
  private lettingGo(): number {
    return Math.sin(Math.PI * clamp(this.sinceLetGo / LET_GO_SECONDS, 0, 1));
  }
}

function blendBends(a: Bends, b: Bends, share: number): Bends {
  return { fingers: blendFingers(a.fingers, b.fingers, share), thumb: blendThumb(a.thumb, b.thumb, share) };
}

/** A pose as the eye sees it, given for the right hand, put in the world for the hand on `side`. */
function asSeen({ at, forward, back, fingers, thumb }: HeldOut, side: number, view: RigView): Wanted {
  const tipped = clamp(view.pitch, TIPPED_WITH_VIEW[0], TIPPED_WITH_VIEW[1]);
  const looking = new Quaternion().setFromEuler(new Euler(tipped, view.yaw, 0, "YXZ"));
  const inWorld = ([right, up, ahead]: V3) => new Vector3(right * side, up, -ahead).applyQuaternion(looking);
  const wrist = inWorld(scale(at, METRES_PER_BLOCK)).add(view.eye);
  return { wrist, turn: turnFacing(inWorld(forward), inWorld(back)), fingers, thumb };
}

/** The fingertips on the point, straight out from the eye to it. */
function tappingAt(point: Vector3, view: RigView): Wanted {
  const forward = point.clone().sub(view.eye).normalize();
  const isSteep = Math.abs(forward.y) > 0.8;
  const back = isSteep ? view.fwd.clone().negate().setY(0) : new Vector3(0, 1, 0);
  const wrist = point.clone().addScaledVector(forward, -TAPPING_LENGTH);
  return { wrist, turn: turnFacing(forward, back), fingers: TAPPING_FINGERS, thumb: TAPPING_THUMB };
}

function outAndBack(seconds: number): number {
  if (seconds < TAP_TOUCHES_AT) return smoothstep(0, 1, seconds / TAP_TOUCHES_AT);
  return 1 - smoothstep(0, 1, (seconds - TAP_TOUCHES_AT) / (TAP_ENDS_AT - TAP_TOUCHES_AT));
}

/** The turn of a rig hand whose fingers point along `forward` and whose back faces as near `back` as it can. */
function turnFacing(forward: Vector3, back: Vector3): Quaternion {
  const behind = forward.clone().normalize().negate();
  const across = back.clone().cross(behind).normalize();
  return new Quaternion().setFromRotationMatrix(new Matrix4().makeBasis(across, behind.clone().cross(across), behind));
}
