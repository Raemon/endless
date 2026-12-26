import type { Vector3 } from "three";
import type { Noise } from "@/lib/sounds";
import type { BlockClimber } from "./blockClimber";
import type { Viewpoint } from "./viewpoint";
import { isOnFoot, type Point, type RigHand } from "./pa";

/** How far off the eye can be from what a hand taps, in metres. */
const TAP_REACH = 0.8;
/** A raised hand is lowered once the body has moved this far from where it was raised, in metres. */
const LOWERED_AFTER_MOVING = 0.4;

/** What an empty hand is asked to do on foot, with nothing to take: a click raises it, more clicks tap with it, and it
 * is lowered as the body walks off. */
export class Gestures {
  private readonly raisedAt: (Point | null)[] = [null, null];

  constructor(
    private readonly climber: BlockClimber,
    private readonly view: Viewpoint,
    private readonly tap: (hand: number, point: Vector3) => void,
  ) {}

  /** Which of the presses are left for the climber to take hold with, or to raise or lower the hand by. */
  press(pressed: [boolean, boolean]): [boolean, boolean] {
    return this.climber.hands.map((hand, index) => pressed[index] && !this.isTap(hand, index)) as [boolean, boolean];
  }

  /** Notices hands raised and lowered; says what that makes heard. */
  follow(): Noise[] {
    const { hands, pos } = this.climber;
    return hands.flatMap((hand, index): Noise[] => {
      const isReady = hand.armed && hand.state === "free" && isOnFoot(this.climber);
      const at = this.raisedAt[index];
      if (!isReady) this.raisedAt[index] = null;
      else if (!at) {
        this.raisedAt[index] = { ...pos };
        return ["raise"];
      } else if (Math.hypot(pos.x - at.x, pos.z - at.z) > LOWERED_AFTER_MOVING) at.x = Infinity;
      return [];
    });
  }

  isRaised(index: number): boolean {
    const at = this.raisedAt[index];
    return at !== null && at.x !== Infinity;
  }

  /** A raised hand with nothing to take taps what is looked at, if it is in reach. */
  private isTap(hand: RigHand, index: number): boolean {
    if (!isOnFoot(this.climber) || !hand.armed || hand.state !== "free") return false;
    const point = this.isRaised(index) && !this.climber.findGrip(hand, true, true) ? this.touchable() : null;
    if (point) this.tap(index, point);
    else {
      // To the rig another press would lower the hand; it is lowered first, so that the press takes hold or raises it.
      hand.armed = false;
      this.raisedAt[index] = null;
    }
    return point !== null;
  }

  private touchable(): Vector3 | null {
    const { aim, forward } = this.view;
    const way = forward.clone().multiplyScalar(TAP_REACH);
    const met = this.climber.world.raycast(aim.x, aim.y, aim.z, way.x, way.y, way.z);
    return met <= 1 ? aim.clone().addScaledVector(way, met) : null;
  }
}
