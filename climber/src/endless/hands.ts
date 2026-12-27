import type { Quaternion, Vector3 } from "three";
import { PA, type RigArm, type RigHold, type RigLip } from "../climber/pa";
import { slantOn } from "./ground";

/** The rig's hands, on stones that lie askew. The climber holds every edge as if it faced along x or z; the hand is drawn
 * square to the stone itself. */
export class AskewHands extends PA.Hands {
  override edgeQuat(hold: RigLip, lean: number, roll: number, out: Quaternion) {
    return square(hold, () => super.edgeQuat(hold, lean, roll, out));
  }

  override edgePos(arm: RigArm, hold: RigLip, lean: number, turn: Quaternion, pose: Float32Array, out: Vector3) {
    return square(hold, () => super.edgePos(arm, hold, lean, turn, pose, out));
  }
}

/** Does something with an edge while it faces the way its stone does. */
function square<T>(hold: RigLip, then: () => T): T {
  const slant = "L" in hold && hold.L ? slantOn(hold as RigHold) : 0;
  if (!slant) return then();
  const { nx, nz } = hold;
  const [cos, sin] = [Math.cos(slant), Math.sin(slant)];
  Object.assign(hold, { nx: nx * cos - nz * sin, nz: nx * sin + nz * cos });
  const done = then();
  Object.assign(hold, { nx, nz });
  return done;
}
