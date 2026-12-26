import { Mesh, Scene, type Vector3 } from "three";
import type { Bone } from "@/engine/figurePass";
import { handBoxesOf, type HandBox } from "@/lib/handMesh";
import { blockyHandOf } from "./blockyHand";
import { METRES_PER_BLOCK, toBlockSpot } from "./metres";
import { LivelyHands } from "./livelyHands";
import { PA, type ClimberLook, type RigView } from "./pa";

/** Longest the rig's own springs are stepped at once. */
const LONGEST_STEP = 1 / 20;

/** The climber's whole body: the skeleton, posed by what they do, and the pieces hung on it. */
export class Figure {
  private readonly uniforms = { uGlow: { value: 1 } };
  private readonly scene = new Scene();
  readonly body = new PA.Body(this.scene, this.uniforms);
  readonly hands = new LivelyHands(this.scene, this.uniforms);
  private readonly climbers = new PA.Climbers(this.body, this.hands, this.uniforms);

  constructor() {
    this.wear("classic");
  }

  /** Dresses the climber; a head takes about a second to make the first time it is worn. */
  wear(look: ClimberLook) {
    this.climbers.select(look);
  }

  pose(seconds: number, view: RigView) {
    const step = Math.min(seconds, LONGEST_STEP);
    this.body.update(step, view);
    this.hands.update(step, view);
    this.climbers.update(step, view.time, view.player.vel.y, view.player.heave);
    this.scene.updateMatrixWorld();
  }

  /** Whether the hands are funwalking's own, made of blocks, rather than the climber's. */
  set hasBlockyHands(isBlocky: boolean) {
    for (const { inner } of this.hands.hands) inner.visible = !isBlocky;
  }

  get hasBlockyHands(): boolean {
    return !this.hands.hands[0].inner.visible;
  }

  /** The boxes of the blocky hands, in the world's blocks, if those are what they have. */
  handBoxes(sky: number): HandBox[] {
    if (!this.hasBlockyHands) return [];
    return this.hands.hands.flatMap((arm) => handBoxesOf(blockyHandOf(arm), arm.side, sky));
  }

  /** The body as rounded sticks, in the world's blocks, for the shadow it casts. */
  bones(): Bone[] {
    const { head, chest, pelvis, legs } = this.body;
    return [
      boneOf(head.position, head.position, 0.12),
      boneOf(chest.position, pelvis.position, 0.17),
      ...legs.flatMap(({ hip, knee, foot }) => [boneOf(hip, knee, 0.085), boneOf(knee, foot.position, 0.065)]),
      ...this.hands.hands.flatMap(({ upper, fore, hand }) => [
        boneOf(upper.position, fore.position, 0.065),
        boneOf(fore.position, hand.position, 0.05),
      ]),
    ];
  }

  /** What is to be drawn of them, in the rig's metres: through their own eyes, all but the head. */
  meshes(): Mesh[] {
    const shown: Mesh[] = [];
    this.scene.traverseVisible((part) => {
      if (part instanceof Mesh && part.material !== this.body.hiddenMat) shown.push(part);
    });
    return shown;
  }
}

function boneOf(from: Vector3, to: Vector3, radius: number): Bone {
  return { from: toBlockSpot(from), to: toBlockSpot(to), radius: radius / METRES_PER_BLOCK };
}
