import { Vector3, type Quaternion } from "three";
import { CarriedHands } from "./carriedHands";
import { LivelyHand } from "./livelyHand";
import { PA, type RigArm, type RigLip, type RigView, type RigWorld } from "./pa";

/** The climber's hands with funwalking's manner. Where a hand is wanted is said here; how near its shoulder, elbow and
 * wrist can bring it is still the rig's to say. */
export class LivelyHands extends PA.Hands {
  private readonly carried = new CarriedHands();
  private readonly lively = this.hands.map((arm, index) => new LivelyHand(arm, index));
  private world: RigWorld | null = null;
  private hasTouched = false;

  tap(hand: number, point: Vector3) {
    this.lively[hand].tap(point);
  }

  /** Whether a tap has touched since last asked. */
  takeTouch(): boolean {
    const hasTouched = this.hasTouched;
    this.hasTouched = false;
    return hasTouched;
  }

  override update(seconds: number, view: RigView) {
    this.world = view.player.world;
    this.carried.advance(view, seconds);
    for (const hand of this.lively) if (hand.prepare(view, this.carried, seconds)) this.hasTouched = true;
    super.update(seconds, view);
    for (const hand of this.lively) hand.bend(view.player, seconds);
  }

  override arm(arm: RigArm, index: number, shoulder: Vector3, turn: Quaternion, how: unknown) {
    if (!this.lively[index].move()) return super.arm(arm, index, shoulder, turn, how);
    // Out of any wall before the arm is laid, so the wrist is bent for where the hand ends up.
    this.keepOut(this.world, arm, 1);
    super.arm(arm, index, shoulder, arm.quat, how);
  }

  override edgePos(arm: RigArm, hold: RigLip, lean: number, turn: Quaternion, pose: Float32Array, out: Vector3) {
    super.edgePos(arm, hold, lean, turn, pose, out);
    const offset = this.lively[this.hands.indexOf(arm)].offsetFrom(hold);
    return offset ? out.add(new Vector3(hold.nx * offset.out, offset.up, hold.nz * offset.out)) : out;
  }

  /** The rig leans a hand over a lip as it comes to press on it; the more it presses, the more it turns to fit. */
  override edgeQuat(lip: RigLip, lean: number, roll: number, out: Quaternion) {
    const turned = this.lively.reduce((sum, hand) => sum + hand.turnAlong(lip), 0);
    return super.edgeQuat(lip, lean, roll + turned * Math.max(0, Math.sin(lean)) ** 4, out);
  }
}
