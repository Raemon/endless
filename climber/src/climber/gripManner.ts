import type { FingerPose } from "@/lib/handMesh";
import { approach, clamp, lerp, smoothstep } from "@/lib/math";
import { mix3 } from "@/lib/rig";
import { TUCKED_CURL } from "./heldOut";
import { METRES_PER_BLOCK } from "./metres";
import type { RigArm, RigLip, RigPlayer, RigWorld } from "./pa";

/** How far in from the edge a finger feels for the top, in metres, and in what steps. */
const FELT_IN = 0.3;
const FEEL_STEP = 0.01;
/** Tops this deep, in blocks, give the fingertips alone, and this deep the whole hand. */
const FINGERTIPS_DEPTH = 0.12;
const WHOLE_HAND_DEPTH = 0.42;
/** A hold worse than this is taken with two fingers, the others tucked in. */
const TWO_FINGERED_BELOW = 0.5;
/** The rig sets a hand this far along a nub that only two fingers fit on, in metres. */
const TWO_FINGERS_ALONG = 0.018;
/** How fast a finger is tucked in, in its share a second: a quick reach is over sooner than a finger can be. */
const TUCK_RATE = 8;
/** After touching a poor hold each finger takes this long to walk in onto it, one after another. */
const SETTLE_SECONDS = 0.16;
const SECONDS_BETWEEN_FINGERS = 0.05;
/** Touching a poor hold the hand lands this far short of it and above, in metres. */
const FEEL_BACK = 0.015;
const FEEL_ABOVE = 0.008;
/** How the fingers shake, rested and tired, by how much and how many times a second: hanging from them they clench too. */
const HANGING = { shake: [0.012, 0.06], perSecond: [9, 17], clench: 0.1 };
const BRACED = { shake: [0, 0.035], perSecond: [5, 8], clench: 0 };
/** Hauling up from a poor hold, the fingers tremble with the effort. */
const HAULING_TREMBLE = 0.03;
/** How far the wrist moves for each radian the fingers shake, in metres. */
const WRIST_SHAKE = 0.1;

/** How one hand has hold of an edge: which of its fingers have something under them, and how settled they are. */
export class GripManner {
  private readonly tucked: number[];
  /** From 0 for fingertips to 1 for the whole hand. */
  private readonly quality: number;
  private heldFor = 0;
  private beat = 0;
  private shake = 0;
  private clench = 0;
  private tuckedShare = 0;

  constructor(
    readonly hold: RigLip,
    { side, fingers }: RigArm,
    world: RigWorld,
  ) {
    const along = hold.two ? TWO_FINGERS_ALONG : 0;
    const depths = fingers.map(([knuckle]) => depthUnder((knuckle.position.x + along) * side, hold, world));
    this.quality = qualityOf(Math.max(...depths));
    this.beat = side * 1.7;
    this.tucked = depths.map((depth, finger) =>
      this.quality < TWO_FINGERED_BELOW && finger >= 2 ? 1 : 1 - smoothstep(0.01, 0.034, depth),
    );
  }

  advance(seconds: number, { stamina, feet, heave }: RigPlayer) {
    this.heldFor += seconds;
    const how = feet === "none" ? HANGING : BRACED;
    const tiring = 1 - smoothstep(0.05, 0.65, stamina);
    this.beat += lerp(how.perSecond[0], how.perSecond[1], tiring) * Math.PI * 2 * seconds;
    const hauling = HAULING_TREMBLE * (1 - this.quality) * heave;
    this.shake = (lerp(how.shake[0], how.shake[1], tiring) + hauling) * Math.sin(this.beat);
    this.clench = how.clench * this.settledShare(0);
  }

  /** How far the hand is from where it holds: short of it while the fingers feel for it, and shaking. */
  offset(): { out: number; up: number } {
    const unsettled = this.unsettled(0);
    return { out: FEEL_BACK * unsettled, up: FEEL_ABOVE * unsettled + WRIST_SHAKE * this.shake };
  }

  /** The rig's grip, each finger as it finds the edge; `closed` is how far the hand has closed on it, reaching. */
  bendOntoEdge(fingers: FingerPose[], closed: number, seconds: number): FingerPose[] {
    this.tuckedShare = approach(this.tuckedShare, closed, TUCK_RATE * seconds);
    return fingers.map(({ curl, splay }, finger) => {
      const unsettled = this.unsettled(finger);
      const held = curl.map((angle) => angle * (1 - 0.25 * unsettled) + this.shake + this.clench);
      const spread = (finger - 1.5) * 0.03 * this.quality * this.settledShare(finger);
      return {
        curl: mix3(held as FingerPose["curl"], TUCKED_CURL, this.tucked[finger] * this.tuckedShare),
        splay: splay + spread,
      };
    });
  }

  private settledShare(finger: number): number {
    return smoothstep(0, 1, clamp((this.heldFor - finger * SECONDS_BETWEEN_FINGERS) / SETTLE_SECONDS, 0, 1));
  }

  private unsettled(finger: number): number {
    return (1 - this.quality) * (1 - this.settledShare(finger));
  }
}

/** How far a hand pressing down on a lip turns its fingers along it, to fit a top too narrow to lie straight across. */
export function turnToFit(lip: RigLip, world: RigWorld): number {
  const depth = depthUnder(0, lip, world);
  return clamp(Math.acos(clamp((depth - 0.02) / HAND_LENGTH, 0, 1)), 0, MOST_TURN);
}
/** From the heel of the hand to its fingertips, in metres, and as far as it turns, in radians. */
const HAND_LENGTH = 0.186;
const MOST_TURN = 0.8;

function qualityOf(depth: number): number {
  return smoothstep(FINGERTIPS_DEPTH, WHOLE_HAND_DEPTH, depth / METRES_PER_BLOCK);
}

/** How far in from the edge there is open top, this far along it. */
function depthUnder(across: number, { x, y, z, nx, nz }: RigLip, world: RigWorld): number {
  const isSolid = (inward: number, up: number) => {
    const [atX, atY, atZ] = [x + nz * across - nx * inward, y + up, z - nx * across - nz * inward];
    return world.blocked(atX - 1e-3, atY - 1e-3, atZ - 1e-3, atX + 1e-3, atY + 1e-3, atZ + 1e-3) !== null;
  };
  let depth = 0;
  while (depth < FELT_IN && isSolid(depth + FEEL_STEP / 2, -0.01) && !isSolid(depth + FEEL_STEP / 2, 0.01))
    depth += FEEL_STEP;
  return depth;
}
