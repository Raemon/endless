import "./threeForRig";
import "./rig/core.js";
import "./rig/world.js";
import "./rig/player.js";
import "./rig/ledge.js";
import "./rig/climberHead.js";
import "./rig/hands.js";
import "./rig/body.js";
import "./rig/climberPaint.js";
import "./rig/climbers.js";
import "./rig/feel.js";
import type { Camera, Group, Quaternion, Scene, Vector3 } from "three";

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
export type RigLedge = { y: number; nx: number; nz: number; alongZ: boolean; e: number; lo: number; hi: number };

/** Where a hand holds: a spot on an edge, which way it faces, and how much of the hand fits (0 tips to 2 all of it). */
export type RigHold = Point & { nx: number; nz: number; cls: number; two: boolean; L: RigLedge };

/** Part of an edge a hand is on, holding it or pressing on it. */
export type RigLip = Point & { nx: number; nz: number; two?: boolean };

export type RigHand = {
  side: -1 | 1;
  state: "free" | "reach" | "grip";
  hold: RigHold | null;
  /** Whether it has been asked to take hold. */
  armed: boolean;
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
  aim: Point & { on: boolean };
  hn: { x: number; z: number };
  hands: [RigHand, RigHand];
  mode: RigMode;
  yaw: number;
  bodyYaw: number;
  height: number;
  eyeOffT: number;
  onGround: boolean;
  crouched: boolean;
  sliding: boolean;
  charging: boolean;
  charge: number;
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
  wr: { side: number } | null;
  reset(at: Point & { yaw: number }): void;
  tick(seconds: number, input: RigInput): void;
  tickLoco(seconds: number, input: RigInput): void;
  fits(x: number, y: number, z: number, height: number): boolean;
  die(cause: string, impact?: number): void;
  releaseHand(hand: RigHand): void;
  findGrip(hand: RigHand, quiet?: boolean, preview?: boolean): RigHold | null;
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
  /** Where the wrist is, and the hand's turn. */
  pos: Vector3;
  quat: Quaternion;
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
  /** Not the rig's: whether they creep flat along, and which hands are raised. */
  isCreeping: boolean;
  raised: boolean[];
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
  /** Lays an arm from its shoulder to its hand, as far as its bones and joints let it go there. */
  arm(arm: RigArm, index: number, shoulder: Vector3, turn: Quaternion, how: unknown): void;
  /** Moves a hand out of what is solid, by such a share of the way; says how far. */
  keepOut(world: RigWorld | null, arm: RigArm, share: number): number;
  /** Where the wrist goes for a hand to hold an edge. */
  edgePos(arm: RigArm, hold: RigLip, lean: number, turn: Quaternion, pose: Float32Array, out: Vector3): Vector3;
  /** How a hand is turned on an edge, leaning so far over it and turned so far along it. */
  edgeQuat(hold: RigLip, lean: number, roll: number, out: Quaternion): Quaternion;
  update(seconds: number, view: RigView): void;
}

export declare class RigFeel {
  out: Point & { pitch: number; roll: number; fov: number };
  update(seconds: number, player: RigPlayer, body: RigBody, time: number, calm: number): RigFeel["out"];
  kick(what: "land" | "catch", side: number, strength: number): void;
}

export declare class RigClimbers {
  constructor(body: RigBody, hands: RigHands, uniforms: RigUniforms);
  select(id: ClimberLook): void;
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
  TUNE: Record<string, number>;
  spring(s: { x: number; v: number }, target: number, omega: number, zeta: number, dt: number): number;
  noise1(x: number): number;
  angDiff(from: number, to: number): number;
};

export const PA = (globalThis as unknown as { PA: Rig }).PA;

/** Standing, walking, crouched or sliding, rather than in the air, in water or on a wall. */
export function isOnFoot({ mode, onGround }: RigPlayer): boolean {
  return mode === "loco" && onGround;
}
