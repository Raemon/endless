import { blendFingers, blendThumb, type FingerPose, type ThumbPose } from "@/lib/handMesh";
import { mix3, normalize, type V3 } from "@/lib/rig";

/** A pose of the hands away from any hold, as the eye sees it, for the right hand (the left mirrors it): where the
 * wrist is (right of, above and ahead of the eye), the way the fingers point and the back of the hand faces, and how
 * the fingers and thumb are bent. */
export type HeldOut = { at: V3; forward: V3; back: V3; fingers: FingerPose[]; thumb: ThumbPose };

const fingersBent = (curl: [number, number, number], spread = 0): FingerPose[] =>
  [0, 1, 2, 3].map((finger) => ({ curl, splay: spread * (finger - 1.5) }));

/** Carried low, fingers loose, just out of sight below the view. */
export const RESTING: HeldOut = {
  at: [0.34, -0.6, 0.45],
  forward: [-0.2, 0.25, 1],
  back: [0.3, 0.85, -0.45],
  fingers: fingersBent([0.15, 0.26, 0.16], 0.03),
  thumb: { spread: 0.35, oppose: 0.5, curl: [0.15, 0.25, 0.2] },
};
/** Raised as the feet leave the ground, fingers open, for balance: their tips come up into the bottom corners of the
 * view. */
export const AIRBORNE: HeldOut = {
  at: [0.31, -0.42, 0.55],
  forward: [-0.12, 0.5, 1],
  back: [0.4, 0.9, 0],
  fingers: fingersBent([0.12, 0.15, 0.1], 0.06),
  thumb: { spread: 0.6, oppose: 0.2, curl: [0.05, 0.1, 0.05] },
};
/** Up and out toward a wall about to be caught: palms toward it, fingers up and open. */
export const REACHING: HeldOut = {
  at: [0.26, -0.07, 0.6],
  forward: [-0.15, 1, 0.45],
  back: [0.1, -0.3, -1],
  fingers: fingersBent([0.25, 0.3, 0.15], 0.05),
  thumb: { spread: 0.7, oppose: 0.3, curl: [0.1, 0.1, 0.05] },
};
/** Swimming: a slow breaststroke, palms down, fingers together. */
export const SWIMMING: HeldOut = {
  at: [0.22, -0.25, 0.55],
  forward: [-0.1, 0, 1],
  back: [0.2, 1, 0],
  fingers: fingersBent([0.05, 0.05, 0.05]),
  thumb: { spread: 0.2, oppose: 0.2, curl: [0.05, 0.05, 0.05] },
};
/** Crawling: low and forward, palms to the ground. */
export const CRAWLING: HeldOut = {
  at: [0.24, -0.3, 0.5],
  forward: [-0.15, -0.15, 1],
  back: [0.3, 1, 0.1],
  fingers: fingersBent([0.15, 0.2, 0.1], 0.05),
  thumb: { spread: 0.6, oppose: 0.1, curl: [0.05, 0.1, 0.05] },
};
/** Raised, ready to reach: up in front, loose, palm away. */
export const RAISED: HeldOut = {
  at: [0.3, -0.22, 0.6],
  forward: [-0.12, 0.85, 0.55],
  back: [0.15, -0.25, -1],
  fingers: fingersBent([0.35, 0.45, 0.3], 0.03),
  thumb: { spread: 0.45, oppose: 0.35, curl: [0.15, 0.2, 0.15] },
};
/** Fingers loosely together, to tap with their tips. */
export const TAPPING_FINGERS = fingersBent([0.2, 0.3, 0.2], 0.02);
export const TAPPING_THUMB: ThumbPose = { spread: 0.25, oppose: 0.6, curl: [0.3, 0.4, 0.3] };
/** Running, the fingers close toward a loose fist. */
export const RUNNING_CURL: [number, number, number] = [0.95, 1.25, 0.8];
/** Fingers wide open, as a hand reaches for a hold. */
export const OPEN_FINGERS = fingersBent([0.04, 0.06, 0.04], 0.1);
export const OPEN_THUMB: ThumbPose = { spread: 0.8, oppose: 0.15, curl: [0.02, 0.05, 0.02] };
/** A finger with nothing under it curls in out of the way. */
export const TUCKED_CURL: [number, number, number] = [1.25, 1.5, 1.0];

export function blendHeld(a: HeldOut, b: HeldOut, amount: number): HeldOut {
  if (amount <= 0) return a;
  return {
    at: mix3(a.at, b.at, amount),
    forward: mix3(normalize(a.forward), normalize(b.forward), amount),
    back: mix3(normalize(a.back), normalize(b.back), amount),
    fingers: blendFingers(a.fingers, b.fingers, amount),
    thumb: blendThumb(a.thumb, b.thumb, amount),
  };
}
