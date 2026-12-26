import { mix3, offset, type V3 } from "@/lib/rig";
import { approach, clamp, easeToward, smoothstep } from "@/lib/math";
import {
  AIRBORNE,
  blendHeld,
  CRAWLING,
  RAISED,
  REACHING,
  RESTING,
  RUNNING_CURL,
  SWIMMING,
  type HeldOut,
} from "./heldOut";
import { METRES_PER_BLOCK } from "./metres";
import { isOnFoot, PA, type RigView } from "./pa";

/** How fast each pose takes over, in its share a second. */
const LIFT_RATE = 7;
const REACH_RATE = 8;
const SWIM_RATE = 4;
const CRAWL_RATE = 6;
const PACE_RATE = 4;
const RAISE_RATE = 7;
const SHOWN_RATE = 6;
/** How far the hands swing with each stride, ahead and back and up and down, at walking pace; twice that running. */
const SWING_AHEAD = 0.045;
const SWING_UP = 0.015;
const STROKES_PER_SECOND = 0.45;
/** A landing dips the hands as a spring, by this much for each block a second the body fell at. */
const LANDING_DIP_PER_SPEED = 0.06;
/** Turning the view leaves the hands a little behind. */
const SWAY_PER_RADIAN_A_SECOND = 0.012;
const MOST_SWAY = 0.035;
/** How far ahead of the eye a wall makes the hands ready to catch it, in metres. */
const WALL_NEAR = 1.1 * METRES_PER_BLOCK;
/** Steeper ground than this has the climber's own hands on it. */
const LEAST_SCRAMBLE = 0.05;

/** Where the walker's empty hands are carried as their own eye sees them: just out of sight and swinging as they walk,
 * closing toward fists at a run, up and open in the air, palms out to a wall ahead, stroking, pawing, or raised. */
export class CarriedHands {
  private lift = 0;
  private reaching = 0;
  private swimming = 0;
  private crawling = 0;
  private pace = 0;
  private stride = 0;
  private stroke = 0;
  private raised = [0, 0];
  private shown = [0, 0];
  private readonly dip = { x: 0, v: 0 };
  private fallSpeed = 0;
  private sway: [number, number] = [0, 0];
  private lastLook: [number, number] | null = null;

  advance(view: RigView, seconds: number) {
    this.takeUpPoses(view, seconds);
    this.keepPace(view, seconds);
    this.shown = view.player.hands.map(({ state }, index) =>
      state === "free" ? approach(this.shown[index], isCarrying(view) ? 1 : 0, SHOWN_RATE * seconds) : 0,
    );
    this.land(view.player.vel.y, isOnFoot(view.player), seconds);
    this.followLook(view, seconds);
  }

  private takeUpPoses(view: RigView, seconds: number) {
    const { player } = view;
    const isAirborne = player.mode === "loco" && !player.onGround;
    const toward = (value: number, isOn: boolean, rate: number) => approach(value, isOn ? 1 : 0, rate * seconds);
    this.lift = toward(this.lift, isAirborne, LIFT_RATE);
    this.reaching = toward(this.reaching, isAirborne && isWallAhead(view), REACH_RATE);
    this.swimming = toward(this.swimming, player.mode === "swim", SWIM_RATE);
    this.crawling = toward(this.crawling, view.isCreeping, CRAWL_RATE);
    this.raised = view.raised.map((isRaised, index) => toward(this.raised[index], isRaised, RAISE_RATE));
  }

  private keepPace(view: RigView, seconds: number) {
    const { vel } = view.player;
    const pace = isOnFoot(view.player) ? Math.min(2, Math.hypot(vel.x, vel.z) / PA.TUNE.walkSpeed) : 0;
    this.pace = approach(this.pace, pace, PACE_RATE * seconds);
    this.stride = view.body.phase * Math.PI * 2;
    this.stroke += seconds * STROKES_PER_SECOND * Math.PI * 2;
  }

  /** How far a hand is where it is carried rather than where the climber's own rig has it, from 0 to 1. */
  shareOf(index: number): number {
    return this.shown[index];
  }

  /** For the hand on `side`, as if it were the right one. */
  poseOf(index: number, side: number): HeldOut {
    const swing = side * Math.cos(this.stride);
    const poses: [HeldOut, number][] = [
      [AIRBORNE, this.lift],
      [REACHING, this.reaching],
      [this.stroking(), this.swimming],
      [pawing(swing, side * Math.sin(this.stride)), this.crawling],
      [RAISED, this.raised[index]],
    ];
    const pose = poses.reduce((under, [over, share]) => blendHeld(under, over, share), this.swung(swing));
    return { ...pose, at: offset(pose.at, [this.shift(side), 1]) };
  }

  private swung(swing: number): HeldOut {
    const running = smoothstep(0.9, 1.6, this.pace);
    return {
      ...RESTING,
      at: offset(RESTING.at, [[0, SWING_UP * Math.abs(Math.sin(this.stride)), SWING_AHEAD * swing], this.pace]),
      fingers: RESTING.fingers.map((finger) => ({ ...finger, curl: mix3(finger.curl, RUNNING_CURL, running) })),
    };
  }

  private stroking(): HeldOut {
    const [out, back] = [Math.cos(this.stroke), Math.sin(this.stroke)];
    return { ...SWIMMING, at: offset(SWIMMING.at, [[0.1 * out, 0.04 * back, 0.12 * back], 1]) };
  }

  /** The way both hands are moved together, for a pose that is mirrored for the left. */
  private shift(side: number): V3 {
    return [this.sway[0] * side, this.dip.x - this.sway[1], 0];
  }

  private land(speedUpward: number, isOnFoot: boolean, seconds: number) {
    if (isOnFoot && this.fallSpeed > 0) this.dip.v -= this.fallSpeed * LANDING_DIP_PER_SPEED;
    this.fallSpeed = isOnFoot ? 0 : Math.max(0, -speedUpward / METRES_PER_BLOCK);
    PA.spring(this.dip, 0, 13, 0.6, seconds);
  }

  private followLook({ yaw, pitch }: RigView, seconds: number) {
    if (this.lastLook && seconds > 0) {
      // The rig's yaw grows to the left.
      const turned = [this.lastLook[0] - yaw, pitch - this.lastLook[1]].map((angle) => angle / seconds);
      this.sway = this.sway.map((value, axis) => {
        const wanted = clamp(-turned[axis] * SWAY_PER_RADIAN_A_SECOND, -MOST_SWAY, MOST_SWAY);
        return easeToward(value, wanted, 10, seconds);
      }) as [number, number];
    }
    this.lastLook = [yaw, pitch];
  }
}

function pawing(ahead: number, up: number): HeldOut {
  return { ...CRAWLING, at: offset(CRAWLING.at, [[0, 0.03 * Math.max(0, up), 0.06 * ahead], 1]) };
}

/** Seen from outside, sliding, rolling or on steep ground, the climber's own arms do better. */
function isCarrying({ first, player, body }: RigView): boolean {
  if (!first) return false;
  if (player.mode === "swim") return true;
  return player.mode === "loco" && !player.sliding && player.rollT <= 0 && body.scramble < LEAST_SCRAMBLE;
}

/** Something at chest height just ahead, the way they look. */
function isWallAhead({ player, eye, yaw }: RigView): boolean {
  const [x, z] = [-Math.sin(yaw) * WALL_NEAR, -Math.cos(yaw) * WALL_NEAR];
  return player.world.raycast(eye.x, eye.y - 0.3, eye.z, x, 0, z) <= 1;
}
