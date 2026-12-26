import { Figure } from "../climber/figure";
import { Gestures } from "../climber/gestures";
import { PA, isOnFoot, type RigEvent, type RigHold, type RigInput } from "../climber/pa";
import { Viewpoint } from "../climber/viewpoint";
import { HillClimber } from "./climber";
import { Ground, type Floor } from "./ground";

/** What the player asks for this frame: which way they push, what they hold down, and what they have just pressed. */
type Intent = {
  forward: number;
  right: number;
  run: boolean;
  jump: boolean;
  crouch: boolean;
  pressed: { jump: boolean; crouch: boolean; letGo: boolean; hands: [boolean, boolean] };
};

const TICK = 1 / 120;

/** Funwalking's walk (`climbingWalk.ts`), standing on this game's hills and speaking its metres. */
class Walk {
  readonly ground: Ground;
  readonly climber: HillClimber;
  readonly view: Viewpoint;
  readonly figure = new Figure();
  readonly events: RigEvent[] = [];
  private readonly gestures: Gestures;
  private readonly input: RigInput = {
    mx: 0, mz: 0, jump: false, jumpPressed: false, crouch: false, crouchPressed: false, letGo: false, run: false,
    grab: [false, false], grabPressed: [false, false], yaw: 0, pitch: 0,
  };
  private owed = 0;
  private time = 0;

  constructor(floor: Floor, private readonly waterAt: (x: number, z: number) => number) {
    this.ground = new Ground(floor);
    this.climber = new HillClimber(this.ground);
    this.view = new Viewpoint(this.ground, { yaw: 0, pitch: 0 });
    this.gestures = new Gestures(this.climber, this.view, (hand, point) => this.figure.hands.tap(hand, point));
  }

  /** Everything of the body that is drawn, to hang in the page's scene. */
  get body() {
    return (this.figure as unknown as { scene: THREE.Scene }).scene;
  }

  put(x: number, y: number, z: number, yaw = this.view.yaw) {
    this.climber.reset({ x, y, z, yaw });
    this.climber.scree.x = this.climber.scree.z = 0;
    this.view.settle(this.climber);
  }

  /** Something outside them moves them, a current or a trunk they lean on, as far as walls allow. */
  push(x: number, z: number) {
    this.climber.pushed(x, z);
  }

  /** What they stand on moves, and they with it. */
  carry(x: number, z: number) {
    const { pos, eye, prevEye } = this.climber;
    for (const point of [pos, eye, prevEye]) {
      point.x += x;
      point.z += z;
    }
  }

  advance(intent: Intent, seconds: number, aspect: number, isStill = false) {
    const { climber, view, gestures } = this;
    const { pos } = climber;
    const level = this.waterAt(pos.x, pos.z);
    this.ground.water = level > -900 ? { y: level } : null;
    if (!isStill) {
      climber.followWorld();
      this.owed = Math.min(this.owed + seconds, 0.1);
      this.ask(intent, gestures.press(intent.pressed.hands));
      for (; this.owed >= TICK; this.owed -= TICK) this.tick();
      for (const type of gestures.follow()) this.events.push({ type });
    }
    this.time += seconds;
    const share = this.owed / TICK;
    view.follow(climber, this.figure.body, { seconds, share, time: this.time, sideways: intent.right, aspect });
    this.pose(seconds);
  }

  /** Where each empty hand would take hold if it were sent now. */
  holds(): (RigHold & { hand: number })[] {
    const { climber } = this;
    if (climber.mode === "mantle" || climber.exhausted) return [];
    return climber.hands.flatMap((hand, index) => {
      const hold = hand.state === "free" ? climber.findGrip(hand, true, true) : null;
      return hold ? [{ ...hold, hand: index }] : [];
    });
  }

  private ask({ forward, right, run, jump, crouch, pressed }: Intent, hands: [boolean, boolean]) {
    const { input } = this;
    Object.assign(input, { mz: forward, mx: right, run, jump: jump || pressed.jump, crouch: crouch || pressed.crouch });
    input.jumpPressed ||= pressed.jump;
    input.crouchPressed ||= pressed.crouch;
    input.letGo ||= pressed.letGo;
    hands.forEach((isPressed, hand) => (input.grabPressed[hand] ||= isPressed));
  }

  private tick() {
    const { climber, input, view } = this;
    input.yaw = view.yaw;
    input.pitch = view.pitch;
    view.beforeTick(climber);
    climber.tick(TICK, input);
    view.afterTick(climber, TICK);
    for (const event of climber.events) view.hear(event);
    this.events.push(...climber.events);
    climber.events.length = 0;
    input.jumpPressed = input.crouchPressed = input.letGo = false;
    input.grabPressed = [false, false];
  }

  private pose(seconds: number) {
    const { climber, view, figure, gestures } = this;
    figure.pose(seconds, {
      player: climber, eye: view.eye, yaw: view.yaw, pitch: view.pitch, bodyYaw: climber.bodyYaw,
      alpha: this.owed / TICK, time: this.time, fwd: view.forward, visible: true, first: view.isFirstPerson,
      hideHead: view.hidesHead, aim: view.aim, body: figure.body, feel: view.feel, cam: view.camera,
      isCreeping: climber.isCreeping, raised: [gestures.isRaised(0), gestures.isRaised(1)],
    });
    if (figure.hands.takeTouch()) this.events.push({ type: "tap" });
  }
}

Object.assign(globalThis, { Climb: { Walk, TUNE: PA.TUNE, isOnFoot } });
