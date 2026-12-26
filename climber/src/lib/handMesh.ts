import { lerp } from "./math";
import {
  basisFacing,
  basisOf,
  cross,
  dot3,
  mix3,
  normalize,
  offset,
  quatOf,
  scale,
  sub,
  turnToward,
  type Quat,
  type V3,
} from "./rig";

/** How a finger is bent: at the knuckle, the middle joint and the last joint, each positive toward the palm, and how
 * far it is spread toward the little finger's side, in radians. */
export type FingerPose = { curl: [number, number, number]; splay: number };
/** How the thumb is turned: out from the hand's side, toward the palm, and bent at its three joints. */
export type ThumbPose = { spread: number; oppose: number; curl: [number, number, number] };
/** A hand: where its wrist is, its rotation (see `handAxes`), and how its fingers and thumb are bent. */
export type HandPose = { wrist: V3; rotation: Quat; fingers: FingerPose[]; thumb: ThumbPose };
/** A box of the arm in the world: its middle, its three axes, half its size along each, its colour in linear
 * light, and how much of the sky reaches it. */
export type HandBox = { center: V3; axes: [V3, V3, V3]; half: V3; color: V3; sky: number };

/** A hand's measures in blocks, chunky beside a body 2.7 blocks tall: a quarter block's lip takes little more than
 * the fingers. */
export const PALM_LENGTH = 0.16;
const PALM_WIDTH = 0.13;
const PALM_THICKNESS = 0.044;
const FINGER_THICKNESS = 0.03;
/** Across the hand from its middle, index to little finger, in blocks. */
const FINGER_ACROSS = [-0.051, -0.017, 0.017, 0.051];
/** The middle finger's bones, knuckle to tip; the other fingers are these times their own share. */
const FINGER_SEGMENTS = [0.066, 0.05, 0.044];
const FINGER_SHARES = [0.94, 1, 0.95, 0.78];
const FINGER_WIDTHS = [0.031, 0.032, 0.03, 0.026];
const THUMB_SEGMENTS = [0.066, 0.042, 0.036];
const THUMB_WIDTH = 0.034;

const SKIN: V3 = [0.62, 0.32, 0.18];
const SKIN_BACK: V3 = [0.58, 0.29, 0.16];
const KNUCKLE: V3 = [0.66, 0.36, 0.22];
const NAIL: V3 = [0.78, 0.55, 0.45];

/** The way across a hand toward its little finger, the way its fingers point and the way its back faces: the
 * columns of its rotation, the first turned round for a left hand, which is a right hand's mirror image. */
function handAxes(rotation: Quat, side: number): [V3, V3, V3] {
  const [across, forward, back] = basisOf(rotation);
  return [scale(across, -side), forward, back];
}

/** The rotation of a hand whose fingers point along `forward` and whose back faces as near `back` as it can. */
export function handRotation(forward: V3, back: V3): Quat {
  return quatOf(basisFacing(forward, back));
}

/** The boxes of a hand alone, to the wrist. */
export function handBoxesOf(hand: HandPose, side: number, sky: number): HandBox[] {
  const [across, forward, back] = handAxes(hand.rotation, side);
  const boxes: HandBox[] = [];
  const box = (center: V3, axes: [V3, V3, V3], half: V3, color: V3) => boxes.push({ center, axes, half, color, sky });
  box(
    offset(hand.wrist, [forward, PALM_LENGTH / 2]),
    [across, forward, back],
    [PALM_WIDTH / 2, PALM_LENGTH / 2, PALM_THICKNESS / 2],
    SKIN_BACK,
  );
  box(
    offset(hand.wrist, [forward, PALM_LENGTH - 0.012], [back, PALM_THICKNESS / 2 - 0.004]),
    [across, forward, back],
    [PALM_WIDTH / 2 - 0.004, 0.014, 0.008],
    KNUCKLE,
  );
  fingerChains(hand, side).forEach((chain, finger) => {
    chain.forEach(({ start, direction, backOf, length }, bone) => {
      const width = FINGER_WIDTHS[finger];
      const sideways = cross(direction, backOf);
      const shade = bone === 1 ? 0.97 : 1;
      box(
        offset(start, [direction, length / 2]),
        [sideways, direction, backOf],
        [width / 2, length / 2 + 0.002, FINGER_THICKNESS / 2],
        scale(SKIN, shade),
      );
      if (bone === 2) {
        box(
          offset(start, [direction, length * 0.62], [backOf, FINGER_THICKNESS / 2 + 0.002]),
          [sideways, direction, backOf],
          [width / 2 - 0.005, length * 0.3, 0.003],
          NAIL,
        );
      }
    });
  });
  thumbChain(hand, side).forEach(({ start, direction, backOf, length }, bone) => {
    const sideways = cross(direction, backOf);
    box(
      offset(start, [direction, length / 2]),
      [sideways, direction, backOf],
      [THUMB_WIDTH / 2, length / 2 + 0.003, (FINGER_THICKNESS + 0.004) / 2],
      bone === 0 ? SKIN_BACK : SKIN,
    );
    if (bone === 2) {
      box(
        offset(start, [direction, length * 0.6], [backOf, FINGER_THICKNESS / 2 + 0.004]),
        [sideways, direction, backOf],
        [THUMB_WIDTH / 2 - 0.006, length * 0.3, 0.003],
        NAIL,
      );
    }
  });
  box(hand.wrist, [across, forward, back], [PALM_WIDTH / 2 - 0.02, 0.02, PALM_THICKNESS / 2 - 0.002], SKIN_BACK);
  return boxes;
}

type Bone = { start: V3; direction: V3; backOf: V3; length: number; end: V3 };

/** Each finger's bones from the knuckle out, index to little finger. */
function fingerChains(hand: HandPose, side: number): Bone[][] {
  const [across, forward, back] = handAxes(hand.rotation, side);
  return hand.fingers.map(({ curl, splay }, finger) => {
    let at = offset(hand.wrist, [forward, PALM_LENGTH], [across, FINGER_ACROSS[finger]], [back, 0.004]);
    let direction = turnToward(forward, across, splay);
    let backOf = back;
    return FINGER_SEGMENTS.map((segment, bone) => {
      [direction, backOf] = bend(direction, backOf, curl[bone]);
      const length = segment * FINGER_SHARES[finger];
      const start = at;
      at = offset(at, [direction, length]);
      return { start, direction, backOf, length, end: at };
    });
  });
}

/** The thumb's bones, from where it leaves the heel of the hand. */
function thumbChain(hand: HandPose, side: number): Bone[] {
  const [across, forward, back] = handAxes(hand.rotation, side);
  const thumbSide = scale(across, -1);
  let at = offset(hand.wrist, [forward, 0.02], [thumbSide, PALM_WIDTH / 2 - 0.03], [back, -0.006]);
  let direction = turnToward(forward, thumbSide, hand.thumb.spread);
  let backOf = back;
  [direction, backOf] = bend(direction, backOf, hand.thumb.oppose);
  // The thumb's nail faces out from the hand's side, as much as its back faces the back of the hand.
  backOf = normalize(offset(backOf, [thumbSide, 0.8]));
  backOf = normalize(sub(backOf, scale(direction, dot3(backOf, direction))));
  return THUMB_SEGMENTS.map((length, bone) => {
    [direction, backOf] = bend(direction, backOf, hand.thumb.curl[bone]);
    const start = at;
    at = offset(at, [direction, length]);
    return { start, direction, backOf, length, end: at };
  });
}

/** A bone bent toward the palm side by `angle`: its direction and the way its back faces, turned together. */
function bend(direction: V3, backOf: V3, angle: number): [V3, V3] {
  const palmward = scale(backOf, -1);
  return [turnToward(direction, palmward, angle), turnToward(backOf, direction, angle)];
}

export function blendFingers(a: FingerPose[], b: FingerPose[], amount: number): FingerPose[] {
  return a.map((finger, index) => ({
    curl: mix3(finger.curl, b[index].curl, amount),
    splay: lerp(finger.splay, b[index].splay, amount),
  }));
}

export function blendThumb(a: ThumbPose, b: ThumbPose, amount: number): ThumbPose {
  return {
    spread: lerp(a.spread, b.spread, amount),
    oppose: lerp(a.oppose, b.oppose, amount),
    curl: mix3(a.curl, b.curl, amount),
  };
}
