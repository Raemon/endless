import type { Quaternion, Vector3 } from "three";
import { PA, type RigArm, type RigHold, type RigLip } from "../climber/pa";
import { facing } from "./ground";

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
  if (!("L" in hold && hold.L)) return then();
  const { nx, nz } = hold;
  Object.assign(hold, facing((hold as RigHold).L));
  const done = then();
  Object.assign(hold, { nx, nz });
  return done;
}
