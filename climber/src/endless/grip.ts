import { Quaternion, Vector3 } from "three";
import { clamp, lerp } from "@/lib/math";
import type { RigArm, RigHold } from "../climber/pa";
import { DEPTHS, drawnEdge, roomAlong, type EdgeSpot, type Room } from "./edge";
import type { Ground } from "./ground";

/** Which joint of the fingers lies on an edge: with a deep top the knuckles do, with less the middle joints, and with least those of the tips. The rig's `cls` counts the other way: 2 is the deepest. */
type Hooked = 0 | 1 | 2;
/** How far in from an edge there must be room for the fingers to be over it from their knuckles, and from their middle joints. */
const ROOM = [0.085, 0.05];
/** From the middle finger, which is at the hold, so much of an edge is under the hand on the thumb's side and on the other; and two fingers need so much. */
const THUMBWARD = 0.028;
const OUTWARD = 0.048;
const TWO_FINGERS = 0.045;
/** How far to either side of a hand the way an edge runs is told from. */
const RUNS = 0.036;

/** How far a joint that lies on an edge is over the top, and out from the face, by which it is; and half as thick as a finger is. */
const OVER = 0.0105;
const OUT = [0.008, 0.004, 0.002];
const FINGER = 0.0095;
/** A palm under an edge leans at least so far out from the face, in radians. */
const PALM_OFF = 0.2;
/** What room it needs over a ledge that is under it, and how long it is from the knuckles to the wrist and a little of the arm. */
const PALM_THICK = 0.03;
const PALM_LONG = 0.12;
/** From the last joint of a finger to its pad. */
const TIP = 0.019;
/** How far fingers open before they close on a top, how far they close at most, and in what steps that is tried. */
const OPEN = -0.45;
const SHUT = 2.1;
/** The rig bends a middle joint back no further than this: past it the knuckle opens instead. */
const STRAIGHT = -0.08;
const CLOSING = 0.09;
const HALVINGS = 5;
/** Numbers to a finger in a pose, and the middle finger. */
const JOINTS = 4;
const MIDDLE = 1;

type Spot = EdgeSpot & Room;
/** How a hand is on an edge as it is drawn: where, which way that faces on the level, which way it runs from left to right, and how that is tilted.
 * `hold` is what it holds, told as if it were there; `out`: which way the edge as a whole looks. */
export type Grip = { spots: Spot[]; out: { nx: number; nz: number }; isFelt: boolean; spot: Spot; hold: RigHold; along: Vector3; tilt: Quaternion; hooked: Hooked };

/** Where and how a hand is to be on an edge that is held. */
export function gripOn(ground: Ground, hold: RigHold, side: -1 | 1): Grip {
  const edge = drawnEdge(ground, hold);
  const rooms = roomAlong(ground, edge);
  const spots = edge.spots.map((spot, index) => ({ ...spot, ...rooms[index] }));
  const [from, to] = [spots[0].at, spots[spots.length - 1].at];
  const [left, right] = side > 0 ? [THUMBWARD, OUTWARD] : [OUTWARD, THUMBWARD];
  const at = to - from > left + right ? clamp(0, from + left, to - right) : (from + to) / 2 + (left - right) / 2;
  const spot = spotAt(spots, clamp(at, from, to));
  const [a, b] = [spotAt(spots, spot.at - RUNS), spotAt(spots, spot.at + RUNS)];
  const along = new Vector3(b.x - a.x, b.y - a.y, b.z - a.z);
  along.normalize();
  const level = Math.hypot(along.x, along.z);
  const [nx, nz] = [-along.z / level, along.x / level];
  const tilt = new Quaternion().setFromUnitVectors(new Vector3(nz, 0, -nx), along);
  const { x, y, z, deep } = spot;
  const hooked = Math.max(2 - hold.cls, deep >= ROOM[0] ? 0 : deep >= ROOM[1] ? 1 : 2) as Hooked;
  const drawn = { ...hold, x, y, z, nx, nz, cls: 2 - hooked, two: edge.isFelt && to - from < TWO_FINGERS };
  return { spots, out: edge, isFelt: edge.isFelt, spot, hold: drawn, along, tilt, hooked };
}

/** An edge at a spot between those that were felt. */
function spotAt(spots: Spot[], at: number): Spot {
  const next = spots.findIndex((spot) => spot.at >= at);
  if (next <= 0) return spots[next < 0 ? spots.length - 1 : 0];
  const [a, b] = [spots[next - 1], spots[next]];
  const share = (at - a.at) / (b.at - a.at);
  const between = (key: Exclude<keyof Spot, "tops">) => lerp(a[key], b[key], share);
  const tops = a.tops.map((top, depth) => lerp(top, b.tops[depth], share));
  return { tops, x: between("x"), y: between("y"), z: between("z"), at, rise: between("rise"), swell: between("swell"), deep: Math.min(a.deep, b.deep), drop: Math.min(a.drop, b.drop) };
}

/** How far over its edge a hand leans at least, for its palm to be clear of the face, and of a ledge close under that. */
export function leastLean({ spot: { swell, drop } }: Grip): number {
  return Math.max(Math.atan(swell) + PALM_OFF, Math.acos(clamp((drop - PALM_THICK) / PALM_LONG, 0, 1)));
}

/** Which way the face of an edge looks. */
function faceOf({ hold: { nx, nz }, along }: Grip, { swell }: EdgeSpot): Vector3 {
  const face = new Vector3(nx * swell, -1, nz * swell).cross(along).normalize();
  return face.x * nx + face.z * nz < 0 ? face.negate() : face;
}

/** Where the joint is that lies on the edge. */
function jointOn(grip: Grip): Vector3 {
  const { hold: { nx, nz }, along, spot, hooked } = grip;
  const top = new Vector3(-nx, spot.rise, -nz).cross(along).normalize();
  if (top.y < 0) top.negate();
  const out = faceOf(grip, spot);
  out.addScaledVector(top, -out.dot(top)).normalize();
  return new Vector3(spot.x, spot.y, spot.z).addScaledVector(top, OVER).addScaledVector(out, OUT[hooked]);
}

/** The joints of a finger from its knuckle to its tip, from the wrist, bent as in a pose and turned with the hand. */
function jointsOf({ fingers, side }: RigArm, finger: number, pose: Float32Array, turn: Quaternion): Vector3[] {
  const [knuckle, middle, last] = fingers[finger];
  const [spread, bends] = [pose[finger * JOINTS + 3], pose.subarray(finger * JOINTS, finger * JOINTS + 3)];
  const at = knuckle.position.clone();
  const joints = [at.clone()];
  let bend = 0;
  [-middle.position.z, -last.position.z, TIP].forEach((long, joint) => {
    bend += bends[joint];
    const ahead = Math.cos(bend) * long;
    at.x -= Math.sin(spread) * ahead;
    at.y -= Math.sin(bend) * long;
    at.z -= Math.cos(spread) * ahead;
    joints.push(at.clone());
  });
  for (const joint of joints) {
    joint.x *= side; // hands are made as right ones
    joint.applyQuaternion(turn);
  }
  return joints;
}

/** Where the wrist is for that joint of the middle finger to lie on the edge. */
export function wristOn(grip: Grip, arm: RigArm, turn: Quaternion, pose: Float32Array, out: Vector3): Vector3 {
  return out.copy(jointOn(grip)).sub(jointsOf(arm, MIDDLE, pose, turn)[grip.hooked]);
}

/** Closes each finger over the edge until it lies on the rock under it: what is bent is the knuckle, or with less room the middle joint.
 * One with no rock under it goes along with the finger beside it. */
export function closeOn(grip: Grip, arm: RigArm, turn: Quaternion, pose: Float32Array) {
  const { hooked, spots } = grip;
  const [first, last] = [spots[0].at, spots[spots.length - 1].at];
  const bending = hooked ? 1 : 0;
  const wrist = new Vector3();
  const closeOne = (finger: number): boolean => {
    const at = finger * JOINTS + bending;
    const [was, knuckle] = [pose[at], pose[finger * JOINTS]];
    const bendTo = (bend: number) => {
      pose[at] = bending ? Math.max(STRAIGHT, bend) : bend;
      if (bending) pose[finger * JOINTS] = knuckle + Math.min(0, bend - STRAIGHT);
    };
    const place = () => finger === MIDDLE && wristOn(grip, arm, turn, pose, wrist); // the others go where it has the hand
    place();
    const beside = besideOf(grip, jointsOf(arm, finger, pose, turn)[hooked].add(wrist));
    if (beside < first - FINGER || beside > last + FINGER) return false;
    const isClear = (bend: number) => {
      bendTo(bend);
      place();
      const joints = jointsOf(arm, finger, pose, turn).slice(hooked + 1);
      return joints.every((joint) => isOff(joint.add(wrist), grip));
    };
    let bend = OPEN;
    while (bend < SHUT && isClear(bend + CLOSING)) bend += CLOSING;
    if (bend >= SHUT) {
      bendTo(was);
      return false;
    }
    let shut = bend + CLOSING;
    for (let halving = 0; halving < HALVINGS; halving++) {
      const between = (bend + shut) / 2;
      if (isClear(between)) bend = between;
      else shut = between;
    }
    bendTo(bend);
    return true;
  };
  const isOn = [false, closeOne(MIDDLE), false, false];
  const used = grip.hold.two ? [0] : [0, 2, 3];
  for (const finger of used) isOn[finger] = closeOne(finger);
  for (const finger of used) if (!isOn[finger]) pose[finger * JOINTS + bending] = pose[(finger === 3 && isOn[2] ? 2 : MIDDLE) * JOINTS + bending];
}

/** How far along an edge a spot is. */
const besideOf = ({ out: { nx, nz }, spot }: Grip, { x, z }: Vector3) => spot.at + (x - spot.x) * nz - (z - spot.z) * nx;

/** Whether a finger's joint is clear of the rock under it. */
function isOff(joint: Vector3, grip: Grip): boolean {
  const { out, spots, along } = grip;
  const spot = spotAt(spots, besideOf(grip, joint));
  const from = new Vector3(joint.x - spot.x, joint.y - spot.y, joint.z - spot.z);
  const inward = -(from.x * out.nx + from.z * out.nz);
  const beyond = DEPTHS.findIndex((depth) => depth > inward);
  const next = beyond < 0 ? DEPTHS.length - 1 : Math.max(1, beyond);
  const slope = (spot.tops[next] - spot.tops[next - 1]) / (DEPTHS[next] - DEPTHS[next - 1]);
  const over = (from.y - spot.tops[next - 1] - slope * (inward - DEPTHS[next - 1])) / Math.hypot(1, slope, along.y / Math.hypot(along.x, along.z));
  return Math.max(over, from.dot(faceOf(grip, spot))) >= FINGER && inward < spot.deep;
}
