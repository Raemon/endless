import { PerspectiveCamera, Vector3 } from "three";
import { approach, clamp, easeToward, lerp, smoothstep } from "@/lib/math";
import { MOST_PITCH, type Camera } from "@/lib/world";
import { toBlocks, toWorldYaw } from "./metres";
import { isOnFoot, PA, type Point, type RigBody, type RigEvent, type RigPlayer, type RigWorld } from "./pa";

/** Across the view, in radians, before effort widens it. */
export const WALKING_FIELD_OF_VIEW = Math.PI / 2;
/** How far behind the camera stands at each notch of the wheel, as a share of the rig's own boom; 0 is in the eyes. */
const ZOOMS = [0, 1, 1.35, 1.8, 2.4];
/** Going over a lip the eye looks down to keep the hands this far under its middle, at most so far, at this speed. */
const HANDS_INSIDE_VIEW = 0.3;
const MOST_NOD = 0.6;
const NOD_SPEED = 3;
/** How far out to the right the camera stands, and how far it keeps from what is behind it, in metres. */
const SHOULDER = 0.36;
const CLEARANCE = 0.22;
/** A camera pulled in this near the head is all but in it, so the head is not drawn. */
const NEAR_HEAD = 0.65;

type Spring = { x: number; v: number };
type Boom = Point & { pivot: number; share: number; length: number };
/** What the boom is set by: how long it is, how far it has risen for a look up, and the way it leans as it rises. */
type Stance = { length: number; rise: number; leanX: number; leanZ: number };

/** The frame being drawn: how long it is, how far between ticks, when, which way they push and the view's shape. */
type Moment = { seconds: number; share: number; time: number; sideways: number; aspect: number };

const spring = (): Spring => ({ x: 0, v: 0 });

/** Where the walker sees from: their own eyes, moved by what the body goes through, or a camera behind the shoulder
 * that rock pushes in. As in the climbing game (`game.js` draw, place and thirdPerson), in the rig's metres. */
export class Viewpoint {
  yaw: number;
  pitch: number;
  readonly eye = new Vector3();
  readonly forward = new Vector3();
  /** Where the line of sight that aims the hands starts. */
  readonly aim = new Vector3();
  readonly camera = new PerspectiveCamera(60, 16 / 9, 0.05, 100);
  readonly feel = new PA.Feel();
  private notch = 0;
  private widened = 0;
  private readonly dip = spring();
  private readonly tip = spring();
  private readonly tilt = spring();
  private readonly widen = spring();
  private shake = 0;
  /** How far the eye looks down beyond where it is turned. */
  private nod = 0;
  private stepBefore = 0;
  private stepNow = 0;
  /** The boom behind the shoulder, as it was last; null while the view is through the eyes. */
  private boom: (Boom & { stance: Stance; reach: number; zoom: number; wall: number }) | null = null;

  constructor(
    private readonly world: RigWorld,
    look: { yaw: number; pitch: number },
    /** Brings a spot near the head to where it may look from. */
    private readonly keepOut: (spot: Point, from?: Point) => void = () => {},
  ) {
    this.yaw = look.yaw;
    this.pitch = look.pitch;
    this.camera.rotation.order = "YXZ";
  }

  get isFirstPerson(): boolean {
    return this.notch === 0;
  }

  get hidesHead(): boolean {
    return !this.isFirstPerson && (this.boom?.length ?? 0) < NEAR_HEAD;
  }

  toggle() {
    this.zoomBy(this.isFirstPerson ? 1 : -this.notch);
  }

  /** Further out with each notch of the wheel rolled back; the last one in is the eyes. */
  zoomBy(notches: number) {
    this.notch = clamp(this.notch + notches, 0, ZOOMS.length - 1);
    if (this.isFirstPerson) this.boom = null;
  }

  look(yawChange: number, pitchChange: number) {
    this.yaw += yawChange;
    this.pitch = clamp(this.pitch + pitchChange, -MOST_PITCH, MOST_PITCH);
  }

  /** The climber has been put somewhere else: the view goes there at once. */
  settle(player: RigPlayer) {
    this.stepBefore = this.stepNow = player.eye.y + player.camStep;
    this.boom = null;
  }

  /** Tells the climber where they aim from, before a tick. */
  beforeTick(player: RigPlayer) {
    player.aim.on = this.boom !== null;
    if (this.boom) Object.assign(player.aim, this.aimFrom(player));
    this.stepBefore = player.eye.y + player.camStep;
  }

  afterTick(player: RigPlayer, seconds: number) {
    this.stepNow = player.eye.y + player.camStep;
    PA.spring(this.dip, 0, 13, 0.6, seconds);
  }

  /** What the body goes through, felt in the knees and the eye. */
  hear(event: RigEvent) {
    const { dip, tip, widen } = this;
    const { v = 0 } = event;
    switch (event.type) {
      case "land":
        return this.feelLanding(event);
      case "grab":
        return this.feelCatch(event);
      case "jump":
        dip.v -= 1.1;
        break;
      case "kick":
        dip.v += 0.55;
        tip.v += 0.6;
        break;
      case "wallJump":
        widen.v += 26;
        dip.v -= 1.1;
        break;
      case "slideStart":
        dip.v -= 0.3;
        break;
      case "slip":
        this.shake = 0.4;
        break;
      case "dyno":
        widen.v += 22 + 26 * (event.charge ?? 0);
        dip.v -= 1.5;
        break;
      case "mantlePlant":
        dip.v -= event.kind === "vault" ? 0.44 : 0.29;
        break;
      case "splash":
        dip.v -= clamp(v * 0.12, 0.3, 2.2);
        break;
      case "lunge":
        dip.v += 0.5;
    }
  }

  private feelLanding({ v = 0, roll, hard }: RigEvent) {
    this.dip.v -= clamp(v * 0.34, 0.2, 4.6) * (roll ? 1.15 : 1);
    if (roll) this.tip.v -= 3.2;
    else if (v > 4) this.feel.kick("land", 0, v);
    if (hard) this.shake = 0.6;
  }

  private feelCatch({ speed = 0, hand = 0 }: RigEvent) {
    const isHard = speed > 2.5;
    this.dip.v -= isHard ? Math.min(speed * 0.075, 1.3) : 0.06;
    if (!isHard) return;
    this.feel.kick("catch", hand, Math.min(1, speed / 9));
    this.tilt.v += hand * Math.min(speed * 0.03, 0.5);
    if (speed > 9) this.shake = 0.3;
  }

  /** Puts the eye where it is `share` of the way from the last tick to the next. */
  follow(player: RigPlayer, body: RigBody, { seconds, share, time, sideways, aspect }: Moment) {
    const at = this.eyeBetweenTicks(player, body.scramble, share);
    PA.spring(this.tip, 0, 11, 0.75, seconds);
    PA.spring(this.tilt, this.tiltFor(player, sideways), 9, 0.85, seconds);
    PA.spring(this.widen, widenFor(player), 6.5, 1, seconds);
    this.nod = approach(this.nod, this.nodFor(player), NOD_SPEED * seconds);
    this.shake = Math.max(0, this.shake - seconds * 2.6);
    const felt = this.feel.update(seconds, player, body, time, 1);
    const shaking = this.shake * this.shake * 0.05;
    const dip = this.dip.x + PA.noise1(time * 37 + 5) * shaking;
    const roll = this.tilt.x + PA.noise1(time * 31) * shaking;
    this.forward.copy(wayOf(this.yaw, this.pitch));
    this.eye.set(at.x + felt.x, at.y + dip + felt.y, at.z + felt.z);
    const { x, y, z } = this.eye;
    this.keepOut(this.eye, between(player.prevEye, player.eye, share));
    at.x += this.eye.x - x;
    at.y += this.eye.y - y;
    at.z += this.eye.z - z;
    if (this.isFirstPerson) {
      this.camera.position.copy(this.eye);
      this.camera.rotation.set(this.pitch - this.nod + this.tip.x * 0.08 + felt.pitch, this.yaw, roll + felt.roll);
    } else {
      const steady = { x: at.x + felt.x * 0.2, y: at.y + felt.y * 0.2, z: at.z + felt.z * 0.2 };
      this.standBehind(player, steady, seconds);
      this.camera.position.set(this.boom!.x, this.boom!.y, this.boom!.z);
      this.keepOut(this.camera.position);
      this.camera.rotation.set(this.pitch, this.yaw, (roll + felt.roll * 0.6) * 0.4);
    }
    this.aim.copy(this.boom ? this.aimFrom(player) : this.eye);
    this.setLens(aspect, felt.fov);
  }

  /** Bent low over steep ground, the head goes out ahead over the hands. */
  private eyeBetweenTicks({ eye, prevEye, bodyYaw }: RigPlayer, bent: number, share: number): Point {
    return {
      x: lerp(prevEye.x, eye.x, share) - Math.sin(bodyYaw) * 0.2 * bent,
      y: lerp(this.stepBefore, this.stepNow, share) - 0.38 * bent,
      z: lerp(prevEye.z, eye.z, share) - Math.cos(bodyYaw) * 0.2 * bent,
    };
  }

  private setLens(aspect: number, effort: number) {
    this.widened = ((this.widen.x + effort) * Math.PI) / 180;
    const across = Math.tan((WALKING_FIELD_OF_VIEW + this.widened) / 2);
    this.camera.aspect = aspect;
    this.camera.fov = (2 * Math.atan(across / aspect) * 180) / Math.PI;
    this.camera.updateProjectionMatrix();
    this.camera.updateMatrixWorld();
  }

  /** The camera in the world's own blocks and angles. A roll keeps its sign: the axes are mirrored, and so is the view. */
  worldCamera(): Camera {
    const { position, rotation } = this.camera;
    const fieldOfView = WALKING_FIELD_OF_VIEW + this.widened;
    return { ...toBlocks(position), yaw: toWorldYaw(rotation.y), pitch: rotation.x, roll: rotation.z, fieldOfView };
  }

  /** Going over a lip the eye looks down, as far as keeps the hands on it in view. */
  private nodFor({ mode, mt, eye }: RigPlayer): number {
    if (mode !== "mantle" || !mt?.brace || !this.isFirstPerson) return 0;
    const below = Math.atan2(eye.y - mt.py, Math.hypot(mt.px - eye.x, mt.pz - eye.z));
    const over = smoothstep(0.55, 0.9, mt.t / mt.dur);
    return clamp(below + this.pitch - HANDS_INSIDE_VIEW, 0, MOST_NOD) * (1 - over);
  }

  private tiltFor(player: RigPlayer, sideways: number): number {
    if (player.mode === "wallrun" && player.wr) return player.wr.side * 0.15;
    if (!isOnFoot(player)) return 0;
    const speed = Math.hypot(player.vel.x, player.vel.z);
    return -sideways * 0.014 * (speed / 7) + (player.sliding ? 0.05 : 0);
  }

  /** From far back, a point along the line of sight nearer the climber, so the few metres a hand looks along still
   * reach the wall. */
  private aimFrom(player: RigPlayer): Vector3 {
    const from = new Vector3(this.boom!.x, this.boom!.y, this.boom!.z);
    const way = wayOf(this.yaw, this.pitch);
    const ahead = way.dot(new Vector3(player.eye.x, player.eye.y, player.eye.z).sub(from)) - 2.5;
    return from.addScaledVector(way, Math.max(0, ahead));
  }

  /** Behind and over the right shoulder, pulled in by what is behind. The boom's length changes with what the climber
   * does and with the wheel, and it rises as they look up; as either eases in, the view turns just enough to keep the
   * crosshair on the point it was on. */
  private standBehind(player: RigPlayer, eye: Point, seconds: number) {
    const was = this.boom;
    const ease = (value: number | undefined, to: number, rate: number) =>
      value === undefined ? to : easeToward(value, to, rate, seconds);
    const isOnWall = player.mode === "hang" || player.mode === "mantle";
    const zoom = ease(was?.zoom, ZOOMS[this.notch], 8);
    const reach = ease(was?.reach, player.mode === "hang" ? 1.95 : player.crouched ? 1.9 : 2.25, 2);
    const wall = ease(was?.wall, isOnWall ? 1 : 0, 3);
    const leanX = lerp(Math.sin(this.yaw), player.hn.x, wall);
    const leanZ = lerp(Math.cos(this.yaw), player.hn.z, wall);
    const lean = Math.hypot(leanX, leanZ) || 1;
    const stance: Stance = {
      length: reach * zoom,
      rise: ease(was?.stance.rise, smoothstep(-0.05, 0.75, this.pitch), 5),
      leanX: leanX / lean,
      leanZ: leanZ / lean,
    };
    if (was) this.keepCrosshair(eye, was, stance, seconds);
    this.boom = { ...this.place(eye, this.yaw, this.pitch, stance, was, seconds), stance, reach, zoom, wall };
  }

  /** Turns the look to what the crosshair would have been on, had the boom stayed as it was: Newton's method on yaw
   * and pitch. */
  private keepCrosshair(eye: Point, was: Boom & { stance: Stance }, stance: Stance, seconds: number) {
    const before = this.place(eye, this.yaw, this.pitch, was.stance, was, seconds);
    const now = this.place(eye, this.yaw, this.pitch, stance, was, seconds);
    if (Math.hypot(now.x - before.x, now.y - before.y, now.z - before.z) < 1e-5) return;
    const way = wayOf(this.yaw, this.pitch);
    const far = 40;
    const met = Math.min(1, this.world.raycast(before.x, before.y, before.z, way.x * far, way.y * far, way.z * far));
    const target = new Vector3(before.x, before.y, before.z).addScaledVector(way, met * far);
    const off = (yaw: number, pitch: number): [number, number] => {
      const from = this.place(eye, yaw, pitch, stance, was, seconds);
      const [dx, dy, dz] = [target.x - from.x, target.y - from.y, target.z - from.z];
      return [PA.angDiff(yaw, Math.atan2(-dx, -dz)), Math.atan2(dy, Math.hypot(dx, dz)) - pitch];
    };
    let [yaw, pitch] = [this.yaw, this.pitch];
    const h = 1e-3;
    for (let round = 0; round < 4; round++) {
      const here = off(yaw, pitch);
      if (Math.abs(here[0]) + Math.abs(here[1]) < 1e-6) break;
      const [byYaw, byPitch] = [off(yaw + h, pitch), off(yaw, pitch + h)];
      const [a, c] = [(byYaw[0] - here[0]) / h, (byYaw[1] - here[1]) / h];
      const [b, d] = [(byPitch[0] - here[0]) / h, (byPitch[1] - here[1]) / h];
      const determinant = a * d - b * c;
      if (Math.abs(determinant) < 1e-6) return;
      yaw -= (d * here[0] - b * here[1]) / determinant;
      pitch -= (a * here[1] - c * here[0]) / determinant;
    }
    const left = off(yaw, pitch);
    const isFound = Math.abs(left[0]) + Math.abs(left[1]) < 1e-3;
    if (!isFound || Math.abs(yaw - this.yaw) > 0.15 || Math.abs(pitch - this.pitch) > 0.15) return;
    this.yaw = yaw;
    this.pitch = clamp(pitch, -MOST_PITCH, MOST_PITCH);
    this.forward.copy(wayOf(this.yaw, this.pitch));
  }

  /** Where the camera stands for a look: from a pivot over the eye, out along the boom until something is in the way.
   * The pivot's height eases, and so does the boom going out again; it comes in at once. */
  private place(eye: Point, yaw: number, pitch: number, stance: Stance, was: Boom | null, seconds: number): Boom {
    const { length, rise, leanX, leanZ } = stance;
    const { world } = this;
    const [sx, sz] = [leanX * 0.25 * rise, leanZ * 0.25 * rise];
    const lift = 0.62 * rise;
    const roof = rise > 0.01 ? world.raycast(eye.x, eye.y + 0.14, eye.z, sx, lift, sz) : 2;
    const risen = roof <= 1 ? Math.max(0, roof - 0.15) : 1;
    const pivotWanted = 0.14 + lift * risen;
    const pivot = was ? easeToward(was.pivot, pivotWanted, 16, seconds) : pivotWanted;
    const from = { x: eye.x + sx * risen, y: eye.y + pivot, z: eye.z + sz * risen };
    const [sin, cos] = [Math.sin(yaw), Math.cos(yaw)];
    const level = Math.cos(pitch);
    const stretched = level * length * lerp(1, 1 / Math.max(0.2, Math.abs(level)), rise * 0.8);
    const bx = sin * stretched + cos * SHOULDER;
    const by = -Math.sin(pitch) * length * (1 - 0.85 * rise) + 0.16 + 0.1 * rise;
    const bz = cos * stretched - sin * SHOULDER;
    const whole = Math.hypot(bx, by, bz);
    const met = world.raycast(from.x, from.y, from.z, bx, by, bz);
    const open = met <= 1 ? Math.max(0.12, met * whole - CLEARANCE) / whole : 1;
    const share = !was || open < was.share ? open : easeToward(was.share, open, 3, seconds);
    return {
      x: from.x + bx * share,
      y: from.y + by * share,
      z: from.z + bz * share,
      pivot,
      share,
      length: share * whole,
    };
  }
}

function widenFor(player: RigPlayer): number {
  const falling = clamp((-player.vel.y - 9) / 14, 0, 1) * 8;
  const gathering = player.charging ? 3 * player.charge : 0;
  const running = 6.5 * smoothstep(0, 1, player.momentum);
  return running + (player.mode === "wallrun" ? 4 : 0) + falling + (player.sliding ? 3 : 0) - gathering;
}

function between(from: Point, to: Point, share: number): Point {
  return { x: lerp(from.x, to.x, share), y: lerp(from.y, to.y, share), z: lerp(from.z, to.z, share) };
}

function wayOf(yaw: number, pitch: number): Vector3 {
  const level = Math.cos(pitch);
  return new Vector3(-Math.sin(yaw) * level, Math.sin(pitch), -Math.cos(yaw) * level);
}
