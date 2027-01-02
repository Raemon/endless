import "./threeForRig";
import "./rig/core.js";
import "./rig/world.js";
import "./rig/player.js";
import "./rig/ledge.js";
import "./rig/climberHead.js";
import "./rig/emberHead.js";
import "./rig/joints.js";
import "./rig/hands.js";
import "./rig/body.js";
import "./rig/climberPaint.js";
import "./rig/emberKit.js";
import "./rig/climbers.js";
import "./rig/feel.js";
import type { RunFace } from "../endless/faces";
import type { BufferGeometry, Camera, Group, Quaternion, Scene, Vector3 } from "three";

/** The rig measures in metres with y up; x runs as the world's does and z as the world's y. */
export type Point = { x: number; y: number; z: number };

export type RigBox = {
  x0: number;
  y0: number;
  z0: number;
  x1: number;
  y1: number;
  z1: number;
  solid: boolean;
  thin: boolean;
  noLedge: boolean;
  kind: string;
};

/** A top edge a hand fits on, along x or z from `lo` to `hi` at `e` across it, facing (nx, nz). */
export type RigLedge = { y: number; nx: number; nz: number; alongZ: boolean; e: number; lo: number; hi: number; box: RigBox };

/** Where a hand holds: a spot on an edge, which way it faces, and how much of the hand fits (0 tips to 2 all of it). */
export type RigHold = Point & { nx: number; nz: number; cls: number; two: boolean; L: RigLedge; isLip?: boolean; isEave?: boolean };

export type WrittenHold = Pick<RigHold, "x" | "y" | "z" | "nx" | "nz" | "isLip">;

/** Part of an edge a hand is on, holding it or pressing on it. */
export type RigLip = Point & { nx: number; nz: number; two?: boolean };

export type RigHand = {
  side: -1 | 1;
  state: "free" | "reach" | "grip";
  hold: RigHold | null;
  /** Whether it has been asked to take hold, and when it last was. */
  armed: boolean;
  /** How long until it can take hold again. */
  cool: number;
  /** Kept up, with nothing in it; and, while it gropes for what it cannot have, when it was sent. Neither asks for anything. */
  raised?: boolean;
  gropedAt?: number | null;
  /** Whether it has something to carry. */
  laden?: boolean;
  pressT: number;
  /** How long it has been reaching, of how long the reach takes. */
  rt: number;
  rdur: number;
};

export type RigEvent = {
  type: string;
  v?: number;
  hand?: number;
  speed?: number;
  charge?: number;
  cls?: number;
  hard?: boolean;
  roll?: boolean;
  wall?: boolean;
  quiet?: boolean;
  kind?: string;
};

export type RigInput = {
  mx: number;
  mz: number;
  jump: boolean;
  jumpPressed: boolean;
  crouch: boolean;
  crouchPressed: boolean;
  letGo: boolean;
  run: boolean;
  grab: [boolean, boolean];
  grabPressed: [boolean, boolean];
  yaw: number;
  pitch: number;
};

export declare class RigWorld {
  killY: number;
  water: { y: number } | null;
  protected _ledgesOf(box: RigBox): RigLedge[];
  query(x0: number, y0: number, z0: number, x1: number, y1: number, z1: number, out?: RigBox[]): RigBox[];
  blocked(x0: number, y0: number, z0: number, x1: number, y1: number, z1: number): RigBox | null;
  /** How much of a move of `d` along an axis a box makes before it meets something. */
  clip(
    ...box: [
      x0: number,
      y0: number,
      z0: number,
      x1: number,
      y1: number,
      z1: number,
      axis: 0 | 1 | 2,
      d: number,
      hit?: { box: RigBox | null } | null,
    ]
  ): number;
  /** How far along the way (dx, dy, dz) from a point something is met, from 0 to 1; 2 if nothing is. */
  raycast(
    ox: number,
    oy: number,
    oz: number,
    dx: number,
    dy: number,
    dz: number,
    info?: { box?: RigBox; axis?: number },
  ): number;
  ledgesNear(x: number, z: number, r: number, out: RigLedge[], y0: number, y1: number): RigLedge[];
}

/** A wall to run along that faces (nx, nz), along (ax, az); `plane` is where its face is, along x or z. */
export type WallAhead = {
  nx: number;
  nz: number;
  ax: number;
  az: number;
  plane: number;
  key: unknown;
  /** For a wall that faces neither along x nor z: a spot on it beside them, for feet and hands. */
  at?: { x: number; z: number };
  face?: RunFace;
};
export type WallRun = WallAhead & { side: number; t: number; release: number; lifted: boolean };

/** Where feet go, and whether there is room to stand up there. */
export type StandSpot = Point & { stand: boolean };

export type RigMode = "loco" | "hang" | "mantle" | "wallrun" | "swim" | "dead";

export declare class RigPlayer {
  constructor(world: RigWorld);
  world: RigWorld;
  gripMode: "hold" | "toggle";
  events: RigEvent[];
  pos: Point;
  vel: Point;
  eye: Point;
  prevEye: Point;
  /** Which way they look. */
  look: Point;
  aim: Point & { on: boolean };
  hn: { x: number; z: number };
  hands: [RigHand, RigHand];
  mode: RigMode;
  yaw: number;
  bodyYaw: number;
  height: number;
  /** How high over the feet the eye is, and is to be. */
  eyeOff: number;
  eyeOffT: number;
  onGround: boolean;
  crouched: boolean;
  sliding: boolean;
  charging: boolean;
  charge: number;
  /** How much longer a press of jump is remembered. */
  jumpBuf: number;
  stamina: number;
  exhausted: boolean;
  momentum: number;
  /** How hard they pull up at this moment, from 0 to 1. */
  heave: number;
  stun: number;
  time: number;
  rollT: number;
  /** What the feet have found, hanging. */
  feet: "ground" | "ledge" | "smear" | "none";
  /** Going over a lip, while they are. */
  mt: {
    t: number;
    dur: number;
    /** Hanging from it first, caught from a jump. */
    deep: boolean;
    /** With the hands pressing on it, each on its own part, if it has one. */
    brace: boolean;
    left: RigLip | null;
    right: RigLip | null;
    /** The side whose foot goes over first. */
    lead: -1 | 1;
    px: number;
    py: number;
    pz: number;
  } | null;
  camStep: number;
  wr: WallRun | null;
  /** How long until they may run along a wall again, and which they ran along last. */
  wrCool: number;
  lastWall: unknown;
  airTime: number;
  jumping: boolean;
  /** How high they stood before they left the ground. */
  baseY?: number;
  /** Which way they face, and what is on their right. */
  fh: { x: number; z: number };
  rt: { x: number; z: number };
  canWallrun(input: RigInput): boolean;
  tryWallrun(input: RigInput): boolean;
  startWallrun(run: WallAhead): boolean;
  /** Whether a wall stands beside them, that way and so far off: where its face is, and if it is as high as their hips. */
  probeWall(dx: number, dz: number, reach: number): { plane: number; hip: boolean } | null;
  reset(at: Point & { yaw: number }): void;
  /** Puts the eye back where the body has it. */
  syncEye(): void;
  tick(seconds: number, input: RigInput): void;
  tickLoco(seconds: number, input: RigInput): void;
  /** Moves a body that hangs by its hands. */
  tickHang(seconds: number, input: RigInput): void;
  /** What a hand presses on as they go over a lip: what it holds, or an edge on its own side. */
  mantleHand(over: object, hand: RigHand): (RigLip & { held?: boolean }) | null;
  /** Somewhere behind an edge at (px, py, pz), facing (nx, nz), to get onto over it: up to `up` higher than it, reached
   * from in front of `from`, and no nearer than `back`. */
  standSpot(px: number, py: number, pz: number, nx: number, nz: number, up?: number, from?: Point, back?: number): StandSpot | null;
  fits(x: number, y: number, z: number, height: number): boolean;
  die(cause: string, impact?: number): void;
  /** Whether they are pulling up. */
  moveUp: boolean;
  /** Whether there is room to rise from the eye to a height, and across to (x, z) over an edge. */
  wayOver(eye: Point, x: number, edge: number, z: number, eyeTo: number): boolean;
  /** Whether they look at rock, or the sky, higher than this. */
  lookingAbove(y: number): boolean;
  /** Leaps from the wall they hang on. */
  launch(): void;
  updateArming(input: RigInput): void;
  updateStamina(seconds: number): void;
  /** What hanging by the hands takes in a second, before what the feet take of it. */
  gripLoad(): number;
  /** Where a hand's shoulder is, or would be with the eye elsewhere, put into `out`. */
  shoulder(hand: RigHand, out: Point, eyeX?: number, eyeY?: number, eyeZ?: number): Point;
  /** Holds not to be taken for a while. */
  ignore: (Point & { r?: number; until: number })[];
  /** Moves the body as far as what is solid allows, along it if it must; notes which ways it was stopped. */
  moveCollide(dx: number, dy: number, dz: number, allowStep: boolean, res: { hx: boolean; hz: boolean; hy: number }): void;
  /** Whether a body could hang from both this spot and the other hand's hold. */
  roomBelow(x: number, y: number, z: number, nx: number, nz: number): boolean;
  feasibleWith(hand: RigHand, x: number, y: number, z: number, nx: number, nz: number, other: RigHand): boolean;
  /** Where a spot along an edge is; and a hold there. */
  edgeX(edge: RigLedge, at: number): number;
  edgeZ(edge: RigLedge, at: number): number;
  makeHold(edge: RigLedge, at: number): RigHold;
  /** The climber as plain data. What is held is written down as where it is, and `holdAt` finds it again. */
  snapshot(): { hands: { hold: WrittenHold | null }[] };
  holdAt(was: WrittenHold): RigHold | null;
  /** Which way along an edge is a hand's own side. */
  ownWay(hand: RigHand, edge: RigLedge): 1 | -1;
  /** How far a hand at (x, z), on an edge facing (nx, nz), would be past the other hand's hold. */
  pastOther(hand: RigHand, x: number, z: number, other: RigHold, nx: number, nz: number): number;
  /** Whether a hand may take an edge at (x, z): on the near side of it, with room for a body that must turn to it, and not just let go. */
  gripSpotOK(hand: RigHand, edge: RigLedge, x: number, z: number, shoulder: Point, square: number): boolean;
  /** Crouched over a lip, the hold to let oneself down by. */
  findLowering(hand: RigHand): RigHold | null;
  updateHands(seconds: number, input: RigInput): void;
  releaseHand(hand: RigHand): void;
  findGrip(hand: RigHand, ...how: [quiet?: boolean, preview?: boolean, nearest?: boolean, ask?: boolean]): RigHold | null;
  emit(type: string, data?: Omit<RigEvent, "type">): void;
}

/** One arm as it is drawn: joints in metres, the hand's turn, and how its fingers and thumb are bent. */
export type RigArm = {
  side: -1 | 1;
  hand: Group;
  upper: Group;
  fore: Group;
  /** The hand's own pieces, fingers included. */
  inner: Group;
  /** Each finger's joints, knuckle to tip, index to little finger; and the thumb's. */
  fingers: Group[][];
  thumb: Group[];
  pose: Float32Array;
  /** Where the wrist is, and where it is to be; and the hand's turn. */
  pos: Vector3;
  tpos: Vector3;
  quat: Quaternion;
  tquat: Quaternion;
  /** What it holds on to. */
  anchor?: RigLip | null;
  /** Where it is put on steep ground. */
  plant?: Point & { lip: RigLip | null };
  /** Bends the fingers toward a pose, or so far from it to another. */
  aim(pose: Float32Array, other?: Float32Array, share?: number): void;
};

export type RigView = {
  player: RigPlayer;
  eye: Vector3;
  yaw: number;
  pitch: number;
  bodyYaw: number;
  alpha: number;
  time: number;
  fwd: Vector3;
  visible: boolean;
  /** Whether the view is through the climber's own eyes. */
  first: boolean;
  hideHead: boolean;
  aim: Vector3;
  body: RigBody;
  feel: RigFeel;
  cam: Camera;
};

type RigUniforms = { uGlow: { value: number } };

export declare class RigBody {
  constructor(scene: Scene, uniforms: RigUniforms);
  root: Group;
  head: Group;
  chest: Group;
  pelvis: Group;
  legs: { hip: Vector3; knee: Vector3; foot: Group }[];
  scramble: number;
  /** Through a stride, from 0 as the left foot lands to 1. */
  phase: number;
  hiddenMat: unknown;
  update(seconds: number, view: RigView): void;
}

export declare class RigHands {
  constructor(scene: Scene, uniforms: RigUniforms);
  root: Group;
  hands: [RigArm, RigArm];
  /** Where the wrist goes for a hand to hold an edge; and how the hand is turned on it, leaning so far over it. */
  edgePos(arm: RigArm, hold: RigLip, lean: number, turn: Quaternion, pose: Float32Array, out: Vector3): Vector3;
  edgeQuat(hold: RigLip, lean: number, roll: number, out: Quaternion): Quaternion;
  /** The lean, no further than `most`, and the roll that bring a hand on an edge in line with its forearm. */
  leanFor(hold: RigLip, forearm: Vector3, most?: number): number;
  rollFor(hold: RigLip, forearm: Vector3): number;
  /** How the fingers are bent on an edge. */
  gripPose(arm: RigArm, hold: RigLip, lean: number): Float32Array;
  /** Brings an arm from its shoulder to where its hand is (`pos`), or as near as it gets; and lays its bones so. */
  arm(arm: RigArm, index: number, shoulder: Vector3, turn: Quaternion, how: { held: boolean }): void;
  bones(arm: RigArm, index: number, shoulder: Vector3): void;
  /** Puts a hand on steep ground ahead of its shoulder, on the lip of a step if there is one. Gives whether there is anything to touch. */
  plant(arm: RigArm, index: number, shoulder: Vector3, ahead: Vector3, right: Vector3, side: -1 | 1, world: RigWorld, feet: number, seconds: number, at: Vector3, turn: Quaternion): boolean;
  /** Which way the body faces, and its right. */
  bf: Vector3;
  br: Vector3;
  /** How a raised hand is held, put into `at` and `turn`. */
  raise(arm: RigArm, hand: RigHand, body: RigBody, shoulder: Vector3, at: Vector3, turn: Quaternion): void;
  /** Last word on where an arm is to be (`tpos`), unless it is held to where it is. */
  ease(arm: RigArm, hand: RigHand, shoulder: Vector3, isHeld: boolean, seconds: number): void;
  /** Up before its shoulder, the elbow bent. */
  ready(arm: RigArm, body: RigBody, shoulder: Vector3, side: number, at: Vector3, turn: Quaternion): void;
  /** A hand's turn with its fingers along (x, z), tipped up so far, and rolled toward its thumb. */
  palmQuat(x: number, z: number, tip: number, roll: number, out: Quaternion): Quaternion;
  update(seconds: number, view: RigView): void;
}

export declare class RigFeel {
  out: Point & { pitch: number; roll: number; fov: number };
  update(seconds: number, player: RigPlayer, body: RigBody, time: number, calm: number): RigFeel["out"];
  kick(what: "land" | "catch", side: number, strength: number): void;
}

export declare class RigClimbers {
  constructor(body: RigBody, hands: RigHands, uniforms: RigUniforms);
  select(id: ClimberLook, made?: { built: Map<ClimberLook, { parts: Map<string, BufferGeometry>; meshes: never[] }> }): void;
  readonly active?: { parts: Map<string, BufferGeometry> };
  update(seconds: number, time: number, speedUpward: number, effort?: number, glance?: number): void;
}

export type ClimberLook = "ember" | "rook" | "classic";

type Rig = {
  World: typeof RigWorld;
  Player: typeof RigPlayer;
  Body: typeof RigBody;
  Hands: typeof RigHands;
  Climbers: typeof RigClimbers;
  Feel: typeof RigFeel;
  HAND_POSES: Record<"reach" | "ready" | "relaxed" | "loose", Float32Array>;
  TUNE: Record<string, number>;
  spring(s: { x: number; v: number }, target: number, omega: number, zeta: number, dt: number): number;
  noise1(x: number): number;
  angDiff(from: number, to: number): number;
};

export const PA = (globalThis as unknown as { PA: Rig }).PA;

export const otherHand = ({ hands }: RigPlayer, { side }: RigHand): RigHand => hands[side < 0 ? 1 : 0];

/** Standing, walking, crouched or sliding, rather than in the air, in water or on a wall. */
export function isOnFoot({ mode, onGround }: RigPlayer): boolean {
  return mode === "loco" && onGround;
}
