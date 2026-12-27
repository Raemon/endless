import { Scene, type Material } from "three";
import { PA, type ClimberLook, type RigView } from "./pa";

/** Longest the rig's own springs are stepped at once. */
const LONGEST_STEP = 1 / 20;

/** The climber's whole body: the skeleton, posed by what they do, and the pieces hung on it. */
export class Figure {
  private readonly uniforms = { uGlow: { value: 1 } };
  readonly scene = new Scene();
  readonly body = new PA.Body(this.scene, this.uniforms);
  readonly hands: InstanceType<typeof PA.Hands>;
  private readonly climbers: InstanceType<typeof PA.Climbers>;

  constructor(Hands = PA.Hands) {
    this.hands = new Hands(this.scene, this.uniforms);
    this.climbers = new PA.Climbers(this.body, this.hands, this.uniforms);
    this.wear("classic");
  }

  /** Dresses the climber; a head takes about a second to make the first time it is worn. */
  wear(look: ClimberLook) {
    this.climbers.select(look);
  }

  /** The paint of the climber's clothes once more, for somebody else's: each needs its own, which knows the ground they stand on. */
  paint(): Material {
    const { ClimberPaint } = PA as unknown as { ClimberPaint: { material(three: unknown, uniforms: object): Material } };
    return ClimberPaint.material((globalThis as unknown as { THREE: unknown }).THREE, this.uniforms);
  }

  pose(seconds: number, view: RigView) {
    const step = Math.min(seconds, LONGEST_STEP);
    // The rig points its limbs at places as if its scene lay at the world's own origin, so while it does, it does.
    const { scene } = this;
    const { parent } = scene;
    const at = scene.position.clone();
    scene.parent = null;
    scene.position.set(0, 0, 0);
    scene.updateMatrixWorld(true);
    this.body.update(step, view);
    this.hands.update(step, view);
    this.climbers.update(step, view.time, view.player.vel.y, view.player.heave);
    scene.parent = parent;
    scene.position.copy(at);
    scene.updateMatrixWorld(true);
  }
}
